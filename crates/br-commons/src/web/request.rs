//! A requisição vista por um handler (`br.commons.web.server.WebRequest`): a crua, mais os parâmetros do caminho e
//! a leitura do corpo pelo `consumes` **da rota** (nunca pelo `Content-Type` do cliente).

use super::form::Form;
use super::route::Route;
use crate::lang::json;
use crate::locale::{ErrorKey, Errors};
use crate::protocol::http::{MediaType, Multipart, Request};
use crate::serializer::{FromJson, SerializerExt};
use std::ops::Deref;

/// Requisição crua + rota + parâmetros do caminho; dá acesso a tudo da crua por `Deref`.
pub struct WebRequest<'a> {
    request: &'a Request,
    route: &'a Route,
    path_params: &'a [(String, String)],
}

impl<'a> WebRequest<'a> {
    /// Monta a visão.
    pub fn new(
        request: &'a Request,
        route: &'a Route,
        path_params: &'a [(String, String)],
    ) -> Self {
        Self {
            request,
            route,
            path_params,
        }
    }

    /// A rota que casou.
    pub fn route(&self) -> &Route {
        self.route
    }

    /// O parâmetro `name` do caminho.
    ///
    /// # Errors
    /// O modelo não tem esse parâmetro.
    pub fn path_param(&self, name: &str) -> Result<&str, String> {
        self.path_params
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
            .ok_or_else(|| {
                Errors::message(ErrorKey::NoPathParam, &[name.into()])
                    .value()
                    .to_owned()
            })
    }

    fn consumes(&self, expected: MediaType) -> Result<(), String> {
        let route = self.route;
        match route.consumes() {
            None => Err(Errors::message(
                ErrorKey::NoRequestBody,
                &[route.method().as_str().into(), route.template().into()],
            )
            .value()
            .to_owned()),
            Some(actual) if actual == expected => Ok(()),
            Some(actual) => Err(Errors::message(
                ErrorKey::NoBodyReader,
                &[
                    actual.value().into(),
                    route.method().as_str().into(),
                    route.template().into(),
                ],
            )
            .value()
            .to_owned()),
        }
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(self.request.body()).into_owned()
    }

    /// O corpo de uma rota `APPLICATION_JSON` como `T`.
    ///
    /// # Errors
    /// A rota não consome JSON, ou o corpo não é um `T` válido.
    pub fn body_json<T: FromJson>(&self) -> Result<T, String> {
        self.consumes(MediaType::ApplicationJson)?;
        let invalid = |cause: String| {
            Errors::message(
                ErrorKey::InvalidBody,
                &[std::any::type_name::<T>().into(), cause.into()],
            )
            .value()
            .to_owned()
        };
        json::from(&self.text())
            .and_then(|document| document.as_type::<T>())
            .map_err(|error| invalid(error.message().to_owned()))
    }

    /// O corpo de uma rota `TEXT_PLAIN`.
    ///
    /// # Errors
    /// A rota não consome texto.
    pub fn body_text(&self) -> Result<String, String> {
        self.consumes(MediaType::TextPlain)?;
        Ok(self.text())
    }

    /// O corpo de uma rota `URL_ENCODED`.
    ///
    /// # Errors
    /// A rota não consome formulário, ou o formulário é malformado.
    pub fn body_form(&self) -> Result<Form, String> {
        self.consumes(MediaType::UrlEncoded)?;
        Form::parse(&self.text())
    }

    /// O corpo de uma rota `MULTIPART_FORM_DATA`.
    ///
    /// # Errors
    /// A rota não consome multipart.
    pub fn body_multipart(&self) -> Result<&Multipart, String> {
        self.consumes(MediaType::MultipartFormData)?;
        Ok(self.request.multipart())
    }
}

impl Deref for WebRequest<'_> {
    type Target = Request;

    fn deref(&self) -> &Request {
        self.request
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json_record;
    use crate::protocol::http::{Method, Response};

    struct Order {
        id: i32,
        name: String,
    }
    json_record!(Order { id, name });

    fn route(consumes: Option<MediaType>) -> Route {
        Route::of(
            Method::Post,
            "/o/{id}",
            consumes,
            MediaType::ApplicationJson,
            "",
            "",
            true,
            |_| Response::no_content(),
        )
        .unwrap()
    }

    fn request(body: &str, content_type: &str) -> Request {
        Request::new(
            "rid",
            Method::Post,
            "/o/7",
            vec![("Content-Type".into(), content_type.into())],
            body.as_bytes().to_vec(),
            Multipart::default(),
        )
        .unwrap()
    }

    #[test]
    fn json_route_reads_json_even_when_the_client_claims_otherwise() {
        let route = route(Some(MediaType::ApplicationJson));
        let raw = request(r#"{"id":7,"name":"x"}"#, "text/plain");
        let params = [("id".to_owned(), "7".to_owned())];
        let web = WebRequest::new(&raw, &route, &params);
        let order = web.body_json::<Order>().unwrap();
        assert_eq!((order.id, order.name.as_str()), (7, "x"));
        assert_eq!(web.path_param("id"), Ok("7"));
        assert!(web.path_param("other").is_err());
        assert_eq!(web.request_id(), "rid");
        web.set_attribute("k", 1_u8);
        assert!(raw.attribute::<u8>("k").is_some());
        let bad = request("{", "application/json");
        assert!(
            WebRequest::new(&bad, &route, &params)
                .body_json::<Order>()
                .is_err()
        );
    }

    #[test]
    fn text_form_and_missing_readers() {
        let params = [];
        let text_route = route(Some(MediaType::TextPlain));
        let raw = request("ola", "text/plain");
        assert_eq!(
            WebRequest::new(&raw, &text_route, &params)
                .body_text()
                .unwrap(),
            "ola"
        );
        assert!(
            WebRequest::new(&raw, &text_route, &params)
                .body_json::<Order>()
                .is_err()
        );

        let form_route = route(Some(MediaType::UrlEncoded));
        let raw = request("a=1&a=2", "application/x-www-form-urlencoded");
        let form = WebRequest::new(&raw, &form_route, &params)
            .body_form()
            .unwrap();
        assert_eq!(form.all("a"), ["1", "2"]);
        let bad = request("a=%zz", "application/x-www-form-urlencoded");
        assert!(
            WebRequest::new(&bad, &form_route, &params)
                .body_form()
                .is_err()
        );

        let none_route = route(None);
        assert!(
            WebRequest::new(&raw, &none_route, &params)
                .body_text()
                .is_err()
        );
        let xml_route = route(Some(MediaType::ApplicationXml));
        assert!(
            WebRequest::new(&raw, &xml_route, &params)
                .body_json::<Order>()
                .is_err()
        );
    }
}

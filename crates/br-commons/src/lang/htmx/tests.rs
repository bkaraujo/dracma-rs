use super::*;
use crate::lang::html::html5::{button, div, input, text};
use crate::protocol::http::{Filter, Method, Multipart, Request, Response, Status};
use crate::serializer::{Map, Node as Json};
use std::time::Duration;

fn request(headers: &[(&str, &str)], path: &str) -> Request {
    Request::new(
        "id",
        Method::Get,
        path,
        headers
            .iter()
            .map(|(n, v)| ((*n).to_owned(), (*v).to_owned()))
            .collect(),
        vec![],
        Multipart::default(),
    )
    .unwrap()
}

#[test]
fn attributes_keep_the_prefix_and_render_escaped() {
    let node = button((
        hx_post("/likes"),
        hx_target("#likes"),
        hx_swap(HxSwap::OuterHtml),
        hx_confirm(&crate::locale::Text::data("Tem \"certeza\"?")),
        hx_preserve(),
        text(&crate::locale::Text::data("Curtir")),
    ));
    assert_eq!(
        node.render(),
        "<button hx-post=\"/likes\" hx-target=\"#likes\" hx-swap=\"outerHTML\" hx-confirm=\"Tem &quot;certeza&quot;?\" hx-preserve>Curtir</button>"
    );
    assert_eq!(hx_params_except(&["a", "b"]).value(), Some("not a,b"));
    assert_eq!(hx_params(&["a", "b"]).value(), Some("a,b"));
    assert_eq!(hx_params_all().value(), Some("*"));
    assert_eq!(
        hx_sync("closest form", HxSync::Replace).value(),
        Some("closest form:replace")
    );
    assert_eq!(
        hx_swap_oob_at(HxSwap::AfterEnd, "#x").value(),
        Some("afterend:#x")
    );
    assert_eq!(hx_on("click", "f()").unwrap().name(), "hx-on:click");
    assert_eq!(
        hx_on_htmx("after-swap", "f()").unwrap().name(),
        "hx-on::after-swap"
    );
    assert!(hx_on("a b", "f()").is_err());
    assert_eq!(
        hx_partial(div(())).render(),
        "<hx-partial><div></div></hx-partial>"
    );
    let mut map = Map::new();
    map.insert("a", Json::Int(1));
    assert_eq!(hx_vals(&Json::Map(map)).value(), Some("{\"a\":1}"));
    assert_eq!(
        input((hx_get("/s"), hx_trigger("keyup changed delay:300ms"))).render(),
        "<input hx-get=\"/s\" hx-trigger=\"keyup changed delay:300ms\">"
    );
}

#[test]
fn swap_spec_is_immutable_and_joins_modifiers() {
    let base = SwapSpec::of(HxSwap::OuterHtml);
    let spec = base
        .settle(Duration::from_millis(100))
        .show(ScrollEdge::Top)
        .scroll_at("#log", ScrollEdge::Bottom)
        .transition()
        .focus_scroll(false);
    assert_eq!(base.token(), "outerHTML");
    assert_eq!(
        spec.token(),
        "outerHTML settle:100ms show:top scroll:#log:bottom transition:true focus-scroll:false"
    );
    assert_eq!(hx_swap_spec(&spec).name(), "hx-swap");
    assert_eq!(
        base.no_show()
            .ignore_title()
            .swap(Duration::from_secs(1))
            .token(),
        "outerHTML show:none ignoreTitle:true swap:1000ms"
    );
}

#[test]
fn request_headers_decide_between_page_navigation_and_fragment() {
    let none = request(&[], "/");
    let hx = HtmxRequest::of(&none);
    assert!(!hx.is_htmx() && !hx.fragment() && !hx.navigation());

    let fragment = request(
        &[
            ("hx-request", "true"),
            ("HX-Target", "#t"),
            ("HX-Trigger", "b"),
            ("HX-Trigger-Name", "n"),
            ("HX-Prompt", "p"),
            ("HX-Current-URL", "/u"),
        ],
        "/",
    );
    let hx = HtmxRequest::of(&fragment);
    assert!(hx.is_htmx() && hx.fragment() && !hx.navigation());
    assert_eq!(
        (
            hx.target(),
            hx.trigger(),
            hx.trigger_name(),
            hx.prompt(),
            hx.current_url()
        ),
        (Some("#t"), Some("b"), Some("n"), Some("p"), Some("/u"))
    );

    let boosted = request(&[("HX-Request", "true"), ("HX-Boosted", "true")], "/");
    let hx = HtmxRequest::of(&boosted);
    assert!(hx.navigation() && !hx.fragment());

    let restore = request(
        &[
            ("HX-Request", "true"),
            ("HX-Boosted", "true"),
            ("HX-History-Restore-Request", "true"),
        ],
        "/",
    );
    let hx = HtmxRequest::of(&restore);
    assert!(hx.history_restore() && !hx.navigation() && !hx.fragment());
    assert!(HtmxRequest::VARY.contains("HX-Boosted"));
}

#[test]
fn response_headers_and_accumulated_triggers() {
    let response = HtmxResponse::of(Response::status(Status::UNPROCESSABLE_CONTENT))
        .retarget("#errors")
        .reswap(HxSwap::InnerHtml)
        .push_url("/orders")
        .trigger(&["a"])
        .trigger(&["b"])
        .trigger_after_swap(&["done"])
        .into_response();
    assert_eq!(response.get_status(), &Status::UNPROCESSABLE_CONTENT);
    assert_eq!(response.get_header("HX-Retarget"), Some("#errors"));
    assert_eq!(response.get_header("HX-Reswap"), Some("innerHTML"));
    assert_eq!(response.get_header("HX-Push-Url"), Some("/orders"));
    assert_eq!(response.get_header("HX-Trigger"), Some("a, b"));
    assert_eq!(response.get_header("HX-Trigger-After-Swap"), Some("done"));

    let detailed = HtmxResponse::of(Response::no_content())
        .trigger(&["plain"])
        .trigger_detailed(&[("toast", Json::Text("Salvo".into()))])
        .redirect("/login")
        .no_push_url()
        .refresh()
        .into_response();
    assert_eq!(
        detailed.get_header("HX-Trigger"),
        Some("{\"plain\":\"\",\"toast\":\"Salvo\"}")
    );
    assert_eq!(detailed.get_header("HX-Redirect"), Some("/login"));
    assert_eq!(detailed.get_header("HX-Push-Url"), Some("false"));
    assert_eq!(detailed.get_header("HX-Refresh"), Some("true"));

    // CR/LF vindo de dado é recusado
    let refused = HtmxResponse::of(Response::no_content())
        .location("/a\r\nX: y")
        .into_response();
    assert_eq!(refused.get_header("HX-Location"), None);
}

#[test]
fn the_embedded_script_is_served_with_immutable_cache_and_etag() {
    let next = |_: &Request| Response::status(Status::NOT_FOUND);
    let script = HtmxScript;
    let served = script.apply(&request(&[], script::PATH), &next);
    assert_eq!(served.get_status(), &Status::OK);
    assert_eq!(
        served.get_header("Content-Type"),
        Some("text/javascript; charset=utf-8")
    );
    assert_eq!(
        served.get_header("Cache-Control"),
        Some("public, max-age=31536000, immutable")
    );
    assert_eq!(served.get_header("ETag"), Some("\"htmx-2.0.11\""));
    assert_eq!(served.body(), HtmxScript::bytes());
    assert!(String::from_utf8_lossy(served.body()).contains("htmx"));

    let cached = script.apply(
        &request(&[("If-None-Match", "\"htmx-2.0.11\"")], script::PATH),
        &next,
    );
    assert_eq!(cached.get_status(), &Status::NOT_MODIFIED);
    assert!(cached.body().is_empty());

    let other = script.apply(&request(&[], "/outro"), &next);
    assert_eq!(other.get_status(), &Status::NOT_FOUND);
    assert_eq!(
        htmx_script().render(),
        "<script src=\"/br/commons/lang/htmx/2.0.11.min.js\"></script>"
    );
}

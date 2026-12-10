//! GTK 4 por FFI: o mínimo para um shell (janela, caixas, rótulos, botões, CSS, teclado, laço principal).
//!
//! # Modelo
//!
//! - Tudo roda na thread principal; [`Widget`] é um ponteiro cru (`!Send`), então o compilador impede o uso em outra thread.
//! - O contêiner pai é dono do filho (a referência flutuante é absorvida em `append`/`set_child`): [`Widget`] é `Copy`
//!   e não conta referências. Um widget só deve ser usado enquanto estiver na árvore.
//! - Um *callback* é um `Box<dyn Fn>` entregue ao GObject como `user_data`; o GObject o libera (`destroy_notify`) quando o
//!   sinal é desconectado ou o widget destruído. Pânico no callback é capturado: nunca cruza a fronteira C.

#![allow(unsafe_code)]

use std::ffi::{CString, c_char, c_double, c_float, c_int, c_uint, c_ulong, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr;

type Ptr = *mut c_void;

#[link(name = "gtk-4")]
#[link(name = "gobject-2.0")]
#[link(name = "gio-2.0")]
#[link(name = "glib-2.0")]
unsafe extern "C" {
    fn g_signal_connect_data(
        instance: Ptr,
        signal: *const c_char,
        handler: Option<unsafe extern "C" fn()>,
        data: Ptr,
        destroy: Option<unsafe extern "C" fn(Ptr, Ptr)>,
        flags: c_uint,
    ) -> c_ulong;
    fn g_object_unref(object: Ptr);
    fn g_application_run(app: Ptr, argc: c_int, argv: *mut *mut c_char) -> c_int;
    fn g_timeout_add_full(
        priority: c_int,
        interval: c_uint,
        function: unsafe extern "C" fn(Ptr) -> c_int,
        data: Ptr,
        notify: Option<unsafe extern "C" fn(Ptr)>,
    ) -> c_uint;

    fn gtk_application_new(id: *const c_char, flags: c_uint) -> Ptr;
    fn gtk_application_window_new(app: Ptr) -> Ptr;
    fn gtk_window_set_title(window: Ptr, title: *const c_char);
    fn gtk_window_set_default_size(window: Ptr, width: c_int, height: c_int);
    fn gtk_window_set_child(window: Ptr, child: Ptr);
    fn gtk_window_present(window: Ptr);

    fn gtk_box_new(orientation: c_int, spacing: c_int) -> Ptr;
    fn gtk_box_append(parent: Ptr, child: Ptr);
    fn gtk_box_remove(parent: Ptr, child: Ptr);
    fn gtk_label_new(text: *const c_char) -> Ptr;
    fn gtk_label_set_text(label: Ptr, text: *const c_char);
    fn gtk_label_set_xalign(label: Ptr, xalign: c_float);
    fn gtk_editable_set_alignment(editable: Ptr, xalign: c_float);
    fn gtk_label_set_wrap(label: Ptr, wrap: c_int);
    fn gtk_label_set_selectable(label: Ptr, selectable: c_int);
    fn gtk_button_new_with_label(label: *const c_char) -> Ptr;
    fn gtk_editable_set_editable(editable: Ptr, editable_flag: c_int);
    fn gtk_editable_set_width_chars(editable: Ptr, n_chars: c_int);
    fn gtk_editable_set_max_width_chars(editable: Ptr, n_chars: c_int);
    fn gtk_text_view_new() -> Ptr;
    fn gtk_text_view_get_buffer(view: Ptr) -> Ptr;
    fn gtk_text_view_set_editable(view: Ptr, setting: c_int);
    fn gtk_text_view_set_wrap_mode(view: Ptr, mode: c_int);
    fn gtk_text_buffer_set_text(buffer: Ptr, text: *const c_char, len: c_int);
    fn gtk_text_buffer_get_bounds(buffer: Ptr, start: *mut c_void, end: *mut c_void);
    fn gtk_text_buffer_get_text(
        buffer: Ptr,
        start: *const c_void,
        end: *const c_void,
        include_hidden: c_int,
    ) -> *mut c_char;
    fn g_free(memory: *mut c_void);
    fn gtk_check_button_new_with_label(label: *const c_char) -> Ptr;
    fn gtk_check_button_get_active(button: Ptr) -> c_int;
    fn gtk_check_button_set_active(button: Ptr, active: c_int);
    fn g_bytes_new(data: *const c_void, size: usize) -> Ptr;
    fn g_bytes_unref(bytes: Ptr);
    fn g_error_free(error: Ptr);
    fn gdk_texture_new_from_bytes(bytes: Ptr, error: *mut Ptr) -> Ptr;
    fn gtk_image_new_from_paintable(paintable: Ptr) -> Ptr;
    fn gtk_image_set_pixel_size(image: Ptr, pixel_size: c_int);
    fn gtk_overlay_new() -> Ptr;
    fn gtk_overlay_set_child(overlay: Ptr, child: Ptr);
    fn gtk_overlay_add_overlay(overlay: Ptr, widget: Ptr);
    fn gtk_grid_new() -> Ptr;
    fn gtk_grid_attach(
        grid: Ptr,
        child: Ptr,
        column: c_int,
        row: c_int,
        width: c_int,
        height: c_int,
    );
    fn gtk_grid_set_row_spacing(grid: Ptr, spacing: c_uint);
    fn gtk_grid_set_column_spacing(grid: Ptr, spacing: c_uint);
    fn gtk_grid_set_column_homogeneous(grid: Ptr, homogeneous: c_int);
    fn gtk_button_set_label(button: Ptr, label: *const c_char);
    fn gtk_entry_new() -> Ptr;
    fn gtk_editable_get_text(editable: Ptr) -> *const c_char;
    fn gtk_editable_set_text(editable: Ptr, text: *const c_char);
    fn gtk_entry_set_placeholder_text(entry: Ptr, text: *const c_char);
    fn gtk_widget_grab_focus(widget: Ptr) -> c_int;
    fn gtk_widget_set_sensitive(widget: Ptr, sensitive: c_int);
    fn gtk_drop_down_new_from_strings(strings: *const *const c_char) -> Ptr;
    fn gtk_drop_down_get_selected(dropdown: Ptr) -> c_uint;
    fn gtk_drop_down_set_selected(dropdown: Ptr, position: c_uint);
    fn gtk_drop_down_set_enable_search(dropdown: Ptr, enable: c_int);
    fn gtk_drop_down_set_expression(dropdown: Ptr, expression: Ptr);
    fn gtk_string_object_get_type() -> usize;
    fn gtk_property_expression_new(
        this_type: usize,
        expression: Ptr,
        property: *const c_char,
    ) -> Ptr;
    fn gtk_scrolled_window_get_vadjustment(window: Ptr) -> Ptr;
    fn gtk_adjustment_get_value(adjustment: Ptr) -> c_double;
    fn gtk_adjustment_set_value(adjustment: Ptr, value: c_double);
    fn gtk_button_get_child(button: Ptr) -> Ptr;
    fn gtk_button_set_child(button: Ptr, child: Ptr);
    fn gtk_button_get_type() -> c_ulong;
    fn gtk_label_get_type() -> c_ulong;
    fn g_type_check_instance_is_a(instance: Ptr, iface_type: c_ulong) -> c_int;
    fn gtk_button_set_has_frame(button: Ptr, has_frame: c_int);
    fn gtk_scrolled_window_new() -> Ptr;
    fn gtk_scrolled_window_set_child(window: Ptr, child: Ptr);
    fn gtk_scrolled_window_set_policy(window: Ptr, horizontal: c_int, vertical: c_int);
    fn gtk_scrolled_window_set_overlay_scrolling(window: Ptr, overlay: c_int);

    fn gtk_widget_add_css_class(widget: Ptr, class: *const c_char);
    fn gtk_widget_remove_css_class(widget: Ptr, class: *const c_char);
    fn gtk_widget_set_hexpand(widget: Ptr, expand: c_int);
    fn gtk_widget_set_vexpand(widget: Ptr, expand: c_int);
    fn gtk_widget_set_halign(widget: Ptr, align: c_int);
    fn gtk_widget_set_valign(widget: Ptr, align: c_int);
    fn gtk_widget_set_visible(widget: Ptr, visible: c_int);
    fn gtk_widget_set_size_request(widget: Ptr, width: c_int, height: c_int);
    fn gtk_widget_set_tooltip_text(widget: Ptr, text: *const c_char);
    fn gtk_widget_get_first_child(widget: Ptr) -> Ptr;
    fn gtk_widget_add_controller(widget: Ptr, controller: Ptr);

    fn gtk_widget_paintable_new(widget: Ptr) -> Ptr;
    fn gtk_widget_get_width(widget: Ptr) -> c_int;
    fn gtk_widget_get_height(widget: Ptr) -> c_int;
    fn gtk_snapshot_new() -> Ptr;
    fn gtk_snapshot_free_to_node(snapshot: Ptr) -> Ptr;
    fn gdk_paintable_snapshot(paintable: Ptr, snapshot: Ptr, width: c_double, height: c_double);
    fn gtk_native_get_renderer(native: Ptr) -> Ptr;
    fn gsk_renderer_render_texture(renderer: Ptr, node: Ptr, viewport: *const c_void) -> Ptr;
    fn gsk_render_node_unref(node: Ptr);
    fn gdk_texture_save_to_png(texture: Ptr, filename: *const c_char) -> c_int;
    fn gtk_event_controller_key_new() -> Ptr;
    fn gtk_gesture_click_new() -> Ptr;
    fn g_object_get(object: Ptr, first_property: *const c_char, ...);
    fn g_object_set(object: Ptr, first_property: *const c_char, ...);
    fn gtk_settings_get_default() -> Ptr;
    fn gtk_css_provider_new() -> Ptr;
    fn gtk_css_provider_load_from_string(provider: Ptr, css: *const c_char);
    fn gtk_window_is_maximized(window: Ptr) -> c_int;
    fn gtk_window_maximize(window: Ptr);
    fn gdk_display_get_default() -> Ptr;
    fn gdk_display_get_monitors(display: Ptr) -> Ptr;
    fn g_list_model_get_item(list: Ptr, position: c_uint) -> Ptr;
    fn gdk_monitor_get_geometry(monitor: Ptr, geometry: *mut [c_int; 4]);
    fn gtk_style_context_add_provider_for_display(display: Ptr, provider: Ptr, priority: c_uint);
    fn gtk_entry_set_visibility(entry: Ptr, visible: c_int);
    fn gtk_widget_get_root(widget: Ptr) -> Ptr;
    fn gtk_file_dialog_new() -> Ptr;
    fn gtk_file_dialog_set_title(dialog: Ptr, title: *const c_char);
    fn gtk_file_dialog_set_modal(dialog: Ptr, modal: c_int);
    fn gtk_file_dialog_set_default_filter(dialog: Ptr, filter: Ptr);
    fn gtk_file_dialog_open(
        dialog: Ptr,
        parent: Ptr,
        cancellable: Ptr,
        callback: unsafe extern "C" fn(Ptr, Ptr, Ptr),
        data: Ptr,
    );
    fn gtk_file_dialog_open_finish(dialog: Ptr, result: Ptr, error: *mut Ptr) -> Ptr;
    fn gtk_file_filter_new() -> Ptr;
    fn gtk_file_filter_set_name(filter: Ptr, name: *const c_char);
    fn gtk_file_filter_add_suffix(filter: Ptr, suffix: *const c_char);
    fn g_file_get_path(file: Ptr) -> *mut c_char;
}

#[link(name = "fontconfig")]
unsafe extern "C" {
    fn FcConfigAppFontAddFile(config: Ptr, file: *const c_char) -> c_int;
}

/// `GTK_STYLE_PROVIDER_PRIORITY_APPLICATION`.
const PRIORITY_APPLICATION: c_uint = 600;
/// `G_PRIORITY_DEFAULT`.
const PRIORITY_DEFAULT: c_int = 0;

/// Texto C: um `NUL` interno encerraria a string cedo, então é descartado.
fn text(value: &str) -> CString {
    CString::new(value.replace('\0', "")).unwrap_or_default()
}

/// Orientação de uma caixa.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Orientation {
    /// Filhos lado a lado.
    Horizontal = 0,
    /// Filhos empilhados.
    Vertical = 1,
}

/// Alinhamento dentro do espaço dado ao widget.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Align {
    /// Ocupa todo o espaço.
    Fill = 0,
    /// Início.
    Start = 1,
    /// Fim.
    End = 2,
    /// Centro.
    Center = 3,
}

/// Teclas modificadoras de um evento de teclado (`GdkModifierType`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Modifiers(c_uint);

impl Modifiers {
    /// Há `Ctrl`?
    pub fn ctrl(self) -> bool {
        self.0 & 4 != 0
    }

    /// Há `Alt`?
    pub fn alt(self) -> bool {
        self.0 & 8 != 0
    }

    /// Há `Shift`?
    pub fn shift(self) -> bool {
        self.0 & 1 != 0
    }
}

/// Teclas que o shell usa (`GDK_KEY_*`); as demais chegam como o código Unicode do caractere.
pub mod key {
    /// `←`.
    pub const LEFT: u32 = 0xff51;
    /// `→`.
    pub const RIGHT: u32 = 0xff53;
    /// `Esc`.
    pub const ESCAPE: u32 = 0xff1b;
    /// `F5`.
    pub const F5: u32 = 0xffc2;
}

/// Um widget na árvore. Ver o modelo de posse no módulo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Widget(Ptr);

type Click = Box<dyn Fn()>;
type KeyPress = Box<dyn Fn(u32, Modifiers) -> bool>;
type Tick = Box<dyn FnMut() -> bool>;
type Close = Box<dyn Fn(i32, i32, bool)>;

/// Roda `f` sem deixar um pânico atravessar a fronteira C.
fn guarded<T: Default>(what: &str, f: impl FnOnce() -> T) -> T {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|_| {
        eprintln!("pânico em callback GTK ({what}) ignorado");
        T::default()
    })
}

unsafe extern "C" fn on_signal(_instance: Ptr, data: Ptr) {
    // SAFETY: `data` é o `Box<Click>` entregue em `connect`, vivo até `drop_box`.
    let callback = unsafe { &*data.cast::<Click>() };
    guarded("sinal", callback);
}

unsafe extern "C" fn on_notify(_instance: Ptr, _pspec: Ptr, data: Ptr) {
    // SAFETY: `data` é o `Box<Click>` entregue em `connect`, vivo até `drop_signal_box`.
    let callback = unsafe { &*data.cast::<Click>() };
    guarded("notificação", callback);
}

unsafe extern "C" fn on_released(
    _gesture: Ptr,
    _presses: c_int,
    _x: c_double,
    _y: c_double,
    data: Ptr,
) {
    // SAFETY: `data` é o `Box<Click>` entregue em `on_press`, vivo até `drop_signal_box`.
    let callback = unsafe { &*data.cast::<Click>() };
    guarded("clique", callback);
}

unsafe extern "C" fn on_key(
    _controller: Ptr,
    keyval: c_uint,
    _keycode: c_uint,
    state: c_uint,
    data: Ptr,
) -> c_int {
    // SAFETY: `data` é o `Box<KeyPress>` entregue em `on_key_press`.
    let callback = unsafe { &*data.cast::<KeyPress>() };
    c_int::from(guarded("tecla", || callback(keyval, Modifiers(state))))
}

unsafe extern "C" fn on_close(window: Ptr, data: Ptr) -> c_int {
    // SAFETY: `data` é o `Box<Close>` entregue em `on_close`; `window` é a janela que fecha.
    let callback = unsafe { &*data.cast::<Close>() };
    // SAFETY: janela viva durante o sinal.
    let (width, height, maximized) = unsafe {
        (
            gtk_widget_get_width(window),
            gtk_widget_get_height(window),
            gtk_window_is_maximized(window) != 0,
        )
    };
    guarded("fechamento", || callback(width, height, maximized));
    // 0: deixa o fechamento seguir.
    0
}

type FileChosen = Box<dyn FnOnce(Option<std::path::PathBuf>)>;

unsafe extern "C" fn on_file_chosen(dialog: Ptr, result: Ptr, data: Ptr) {
    // SAFETY: `data` veio de `Box::into_raw` em `choose_file` e só chega aqui uma vez.
    let callback = unsafe { Box::from_raw(data.cast::<FileChosen>()) };
    let mut error: Ptr = ptr::null_mut();
    // SAFETY: `dialog` é o diálogo de `choose_file` e `result` o resultado da abertura; o arquivo devolvido e o texto do
    // caminho são nossos (soltos aqui); cancelar devolve nulo com um `GError`, liberado aqui; a referência ao diálogo, criada
    // em `choose_file`, é solta no fim.
    let path = unsafe {
        let file = gtk_file_dialog_open_finish(dialog, result, &raw mut error);
        if !error.is_null() {
            g_error_free(error);
        }
        let path = if file.is_null() {
            None
        } else {
            let raw = g_file_get_path(file);
            g_object_unref(file);
            if raw.is_null() {
                None
            } else {
                let path = std::ffi::CStr::from_ptr(raw).to_string_lossy().into_owned();
                g_free(raw.cast());
                Some(std::path::PathBuf::from(path))
            }
        };
        g_object_unref(dialog);
        path
    };
    guarded("arquivo escolhido", || (*callback)(path));
}

unsafe extern "C" fn on_tick(data: Ptr) -> c_int {
    // SAFETY: `data` é o `Box<Tick>` entregue em `every`; só esta função o usa, na thread principal.
    let callback = unsafe { &mut *data.cast::<Tick>() };
    // Em pânico devolve `false` (0): a fonte é removida.
    c_int::from(guarded("temporizador", callback))
}

unsafe extern "C" fn drop_signal_box<T>(data: Ptr, _closure: Ptr) {
    // SAFETY: `data` veio de `Box::into_raw` do mesmo `T`, e o GObject chama isto uma única vez.
    drop(unsafe { Box::from_raw(data.cast::<T>()) });
}

unsafe extern "C" fn drop_source_box<T>(data: Ptr) {
    // SAFETY: idem, para o destroy-notify de uma fonte do laço.
    drop(unsafe { Box::from_raw(data.cast::<T>()) });
}

/// Conecta `signal` de `instance` a `handler`, que recebe o `Box<T>` como último argumento.
///
/// # Safety
/// `handler` deve ter a assinatura C do sinal e tratar `data` como `&T`.
unsafe fn connect<T>(instance: Ptr, signal: &str, handler: unsafe extern "C" fn(), value: T) {
    let data = Box::into_raw(Box::new(value)).cast::<c_void>();
    let name = text(signal);
    // SAFETY: instância viva (chamador); `data` é liberado por `drop_signal_box::<T>`.
    unsafe {
        g_signal_connect_data(
            instance,
            name.as_ptr(),
            Some(handler),
            data,
            Some(drop_signal_box::<T>),
            0,
        )
    };
}

impl Widget {
    /// Caixa vertical com `spacing` px entre os filhos.
    pub fn vbox(spacing: i32) -> Self {
        // SAFETY: cria um widget novo.
        Self(unsafe { gtk_box_new(Orientation::Vertical as c_int, spacing) })
    }

    /// Caixa horizontal com `spacing` px entre os filhos.
    pub fn hbox(spacing: i32) -> Self {
        // SAFETY: cria um widget novo.
        Self(unsafe { gtk_box_new(Orientation::Horizontal as c_int, spacing) })
    }

    /// Rótulo, alinhado à esquerda.
    pub fn label(value: &str) -> Self {
        let value = text(value);
        // SAFETY: `value` vive durante a chamada; o GTK copia o texto.
        let label = unsafe { gtk_label_new(value.as_ptr()) };
        // SAFETY: `label` acabou de ser criado.
        unsafe { gtk_label_set_xalign(label, 0.0) };
        Self(label)
    }

    /// Botão com texto; `on_click` roda na thread principal a cada clique.
    pub fn button(value: &str, on_click: impl Fn() + 'static) -> Self {
        let value = text(value);
        // SAFETY: `value` vive durante a chamada.
        let button = unsafe { gtk_button_new_with_label(value.as_ptr()) };
        // SAFETY: `on_signal` tem a assinatura de `clicked` (instância, user_data); o box é liberado pelo GObject.
        unsafe {
            let handler = std::mem::transmute::<
                unsafe extern "C" fn(Ptr, Ptr),
                unsafe extern "C" fn(),
            >(on_signal);
            connect::<Click>(button, "clicked", handler, Box::new(on_click));
        }
        Self(button)
    }

    /// Botão cujo conteúdo é `child` (um widget qualquer, no lugar do texto).
    pub fn button_with(child: Self, on_click: impl Fn() + 'static) -> Self {
        let button = Self::button("", on_click);
        // SAFETY: `button.0` é um botão vivo e `child.0` um widget novo, que passa a ser filho dele.
        unsafe { gtk_button_set_child(button.0, child.0) };
        button
    }

    /// Botão com um ícone (`glyph`, de uma fonte de ícones: classe `dr-fa`) e o texto ao lado, alinhados à esquerda.
    pub fn icon_button(glyph: &str, value: &str, on_click: impl Fn() + 'static) -> Self {
        let button = Self::button("", on_click);
        let row = Self::hbox(6);
        row.append(
            Self::label(glyph)
                .class("dr-fa")
                .centered()
                .min_width(20)
                .expand(false, false),
        );
        row.append(Self::label(value).left().expand(true, false));
        // SAFETY: `button.0` é um botão vivo e `row.0` um widget novo, que passa a ser filho dele.
        unsafe { gtk_button_set_child(button.0, row.0) };
        button
    }

    /// Campo editável ou só de leitura (`entry`).
    pub fn set_editable(self, editable: bool) {
        // SAFETY: `self` é um campo vivo.
        unsafe { gtk_editable_set_editable(self.0, c_int::from(editable)) };
    }

    /// Alinha o texto do campo (`entry`): 0 à esquerda, 0,5 no centro, 1 à direita.
    #[must_use]
    pub fn align_text(self, xalign: f32) -> Self {
        // SAFETY: `self` é um campo vivo.
        unsafe { gtk_editable_set_alignment(self.0, xalign) };
        self
    }

    /// Largura natural do campo, em caracteres (o campo cresce se o pai der mais espaço).
    pub fn chars(self, n: i32) -> Self {
        // SAFETY: `self` é um campo vivo.
        unsafe {
            gtk_editable_set_width_chars(self.0, n);
            gtk_editable_set_max_width_chars(self.0, n);
        }
        self
    }

    /// Esconde o que se digita no campo (`entry`), como numa senha.
    #[must_use]
    pub fn masked(self) -> Self {
        // SAFETY: `self` é um campo vivo.
        unsafe { gtk_entry_set_visibility(self.0, 0) };
        self
    }

    /// Abre o diálogo de escolher um arquivo, sobre a janela deste widget. `filter` nomeia o filtro e as extensões aceitas
    /// (sem o ponto); `chosen` recebe o caminho escolhido, ou `None` se o usuário cancelou.
    pub fn choose_file(
        self,
        title: &str,
        filter: (&str, &[&str]),
        chosen: impl FnOnce(Option<std::path::PathBuf>) + 'static,
    ) {
        let (title, name) = (text(title), text(filter.0));
        let callback: Box<FileChosen> = Box::new(Box::new(chosen));
        // SAFETY: o diálogo e o filtro são novos; o diálogo copia o título e guarda a própria referência ao filtro, então
        // soltamos a nossa; a referência ao diálogo é solta em `on_file_chosen`, que também libera `callback`.
        unsafe {
            let dialog = gtk_file_dialog_new();
            gtk_file_dialog_set_title(dialog, title.as_ptr());
            gtk_file_dialog_set_modal(dialog, 1);
            let files = gtk_file_filter_new();
            gtk_file_filter_set_name(files, name.as_ptr());
            for suffix in filter.1 {
                let suffix = text(suffix);
                gtk_file_filter_add_suffix(files, suffix.as_ptr());
            }
            gtk_file_dialog_set_default_filter(dialog, files);
            g_object_unref(files);
            gtk_file_dialog_open(
                dialog,
                gtk_widget_get_root(self.0),
                ptr::null_mut(),
                on_file_chosen,
                Box::into_raw(callback).cast(),
            );
        }
    }

    /// Área de texto de várias linhas, com quebra por palavra.
    pub fn textarea() -> Self {
        // SAFETY: cria o widget; modo de quebra 2 = `GTK_WRAP_WORD`.
        unsafe {
            let view = gtk_text_view_new();
            gtk_text_view_set_wrap_mode(view, 2);
            Self(view)
        }
    }

    /// O texto de uma área de texto ([`Widget::textarea`]).
    pub fn area_text(self) -> String {
        // `GtkTextIter` é uma estrutura opaca de 80 bytes; dois blocos alinhados bastam para recebê-los.
        let mut start = [0_u64; 16];
        let mut end = [0_u64; 16];
        // SAFETY: `self` é uma área de texto viva; os iteradores têm espaço de sobra e o GTK os preenche; o texto devolvido é
        // nosso (liberado com `g_free` depois da cópia).
        unsafe {
            let buffer = gtk_text_view_get_buffer(self.0);
            gtk_text_buffer_get_bounds(buffer, start.as_mut_ptr().cast(), end.as_mut_ptr().cast());
            let raw =
                gtk_text_buffer_get_text(buffer, start.as_ptr().cast(), end.as_ptr().cast(), 1);
            if raw.is_null() {
                return String::new();
            }
            let copy = std::ffi::CStr::from_ptr(raw).to_string_lossy().into_owned();
            g_free(raw.cast());
            copy
        }
    }

    /// Troca o texto de uma área de texto.
    pub fn set_area_text(self, value: &str) {
        let value = text(value);
        // SAFETY: `self` é uma área de texto viva; o GTK copia o texto (-1 = até o nulo).
        unsafe { gtk_text_buffer_set_text(gtk_text_view_get_buffer(self.0), value.as_ptr(), -1) };
    }

    /// Área de texto editável ou só de leitura.
    pub fn set_area_editable(self, editable: bool) {
        // SAFETY: `self` é uma área de texto viva.
        unsafe { gtk_text_view_set_editable(self.0, c_int::from(editable)) };
    }

    /// Caixa de seleção com `label`, marcada se `active`; `on_toggle` roda a cada mudança (do usuário ou de [`Widget::set_checked`]).
    pub fn check(label: &str, active: bool, on_toggle: impl Fn() + 'static) -> Self {
        let label = text(label);
        // SAFETY: `label` vive durante a chamada.
        let check = unsafe {
            let check = gtk_check_button_new_with_label(label.as_ptr());
            gtk_check_button_set_active(check, c_int::from(active));
            check
        };
        // SAFETY: `on_signal` tem a assinatura de `toggled` (instância, user_data); o box é liberado pelo GObject.
        unsafe {
            let handler = std::mem::transmute::<
                unsafe extern "C" fn(Ptr, Ptr),
                unsafe extern "C" fn(),
            >(on_signal);
            connect::<Click>(check, "toggled", handler, Box::new(on_toggle));
        }
        Self(check)
    }

    /// A caixa de seleção está marcada?
    pub fn checked(self) -> bool {
        // SAFETY: `self.0` é uma caixa de seleção viva (só se obtém por [`Widget::check`]).
        unsafe { gtk_check_button_get_active(self.0) != 0 }
    }

    /// Marca ou desmarca a caixa de seleção (dispara `on_toggle`).
    pub fn set_checked(self, active: bool) {
        // SAFETY: como em [`Widget::checked`].
        unsafe { gtk_check_button_set_active(self.0, c_int::from(active)) };
    }

    /// Imagem (PNG, JPEG...) desenhada com `size` px de lado, ou `None` se os bytes não forem uma imagem que o GTK leia.
    pub fn image(data: &[u8], size: i32) -> Option<Self> {
        let mut error: Ptr = ptr::null_mut();
        // SAFETY: `g_bytes_new` copia `data`; a textura guarda a própria referência, então soltamos a nossa; em erro o GLib
        // devolve um `GError` que liberamos aqui; a imagem nova é dona de uma referência à textura.
        unsafe {
            let bytes = g_bytes_new(data.as_ptr().cast(), data.len());
            let texture = gdk_texture_new_from_bytes(bytes, &raw mut error);
            g_bytes_unref(bytes);
            if texture.is_null() {
                if !error.is_null() {
                    g_error_free(error);
                }
                return None;
            }
            let image = gtk_image_new_from_paintable(texture);
            g_object_unref(texture);
            gtk_image_set_pixel_size(image, size);
            Some(Self(image))
        }
    }

    /// Sobreposição: `child` ocupa tudo e as camadas de [`add_overlay`](Self::add_overlay) ficam por cima, na ordem em que entram.
    pub fn overlay(child: Self) -> Self {
        // SAFETY: cria o widget e entrega `child` a ele, que passa a ser o dono.
        unsafe {
            let overlay = gtk_overlay_new();
            gtk_overlay_set_child(overlay, child.0);
            Self(overlay)
        }
    }

    /// Põe `layer` por cima do conteúdo desta sobreposição. A camada recebe os cliques da área que ocupa: nada passa para baixo.
    pub fn add_overlay(self, layer: Self) {
        // SAFETY: `self` é uma sobreposição viva (só `overlay` as cria); `layer` é novo e passa a ser da sobreposição.
        unsafe { gtk_overlay_add_overlay(self.0, layer.0) };
    }

    /// Grade com `spacing` px entre linhas e colunas, de colunas de mesma largura.
    pub fn grid(spacing: u32) -> Self {
        // SAFETY: cria um widget novo e ajusta só ele.
        unsafe {
            let grid = gtk_grid_new();
            gtk_grid_set_row_spacing(grid, spacing);
            gtk_grid_set_column_spacing(grid, spacing);
            gtk_grid_set_column_homogeneous(grid, 1);
            Self(grid)
        }
    }

    /// Põe `child` na célula (`column`, `row`) desta grade.
    pub fn attach(self, child: Self, column: i32, row: i32) {
        // SAFETY: `self` é uma grade viva (só `grid` as cria); `child` é novo ou solto.
        unsafe { gtk_grid_attach(self.0, child.0, column, row, 1, 1) };
    }

    /// Troca o texto de um botão.
    pub fn set_label(self, value: &str) {
        let value = text(value);
        // SAFETY: `self` é um botão vivo; o GTK copia o texto.
        unsafe { gtk_button_set_label(self.0, value.as_ptr()) };
    }

    /// Campo de texto de uma linha.
    pub fn entry(placeholder: &str) -> Self {
        let placeholder = text(placeholder);
        // SAFETY: cria o widget; o GTK copia o texto.
        unsafe {
            let entry = gtk_entry_new();
            gtk_entry_set_placeholder_text(entry, placeholder.as_ptr());
            Self(entry)
        }
    }

    /// O texto de um campo (`entry`).
    pub fn entry_text(self) -> String {
        // SAFETY: `self` é um campo vivo; o texto devolvido pertence ao campo e é copiado antes de qualquer outra chamada.
        unsafe {
            let raw = gtk_editable_get_text(self.0);
            if raw.is_null() {
                return String::new();
            }
            std::ffi::CStr::from_ptr(raw).to_string_lossy().into_owned()
        }
    }

    /// Troca o texto de um campo.
    pub fn set_entry_text(self, value: &str) {
        let value = text(value);
        // SAFETY: `self` é um campo vivo; o GTK copia o texto.
        unsafe { gtk_editable_set_text(self.0, value.as_ptr()) };
    }

    /// Chama `f` a cada mudança do texto do campo.
    pub fn on_changed(self, f: impl Fn() + 'static) {
        // SAFETY: `on_signal` tem a assinatura de `changed` (instância, user_data); o box é liberado pelo GObject.
        unsafe {
            let handler = std::mem::transmute::<
                unsafe extern "C" fn(Ptr, Ptr),
                unsafe extern "C" fn(),
            >(on_signal);
            connect::<Click>(self.0, "changed", handler, Box::new(f));
        }
    }

    /// Chama `f` quando o usuário aperta Enter no campo.
    pub fn on_activate(self, f: impl Fn() + 'static) {
        // SAFETY: `on_signal` tem a assinatura de `activate` (instância, user_data); o box é liberado pelo GObject.
        unsafe {
            let handler = std::mem::transmute::<
                unsafe extern "C" fn(Ptr, Ptr),
                unsafe extern "C" fn(),
            >(on_signal);
            connect::<Click>(self.0, "activate", handler, Box::new(f));
        }
    }

    /// Lista suspensa de `items`, com busca ao digitar. Nada fica selecionado além do primeiro item.
    pub fn dropdown(items: &[String]) -> Self {
        let owned: Vec<CString> = items.iter().map(|item| text(item)).collect();
        let mut pointers: Vec<*const c_char> = owned.iter().map(|item| item.as_ptr()).collect();
        pointers.push(ptr::null());
        // SAFETY: o vetor é terminado em nulo e as strings vivem durante a chamada (o GTK copia); a expressão de propriedade
        // `string` do `GtkStringObject` é o que a busca por digitação compara; o dropdown fica dono da expressão.
        unsafe {
            let dropdown = gtk_drop_down_new_from_strings(pointers.as_ptr());
            let expression = gtk_property_expression_new(
                gtk_string_object_get_type(),
                ptr::null_mut(),
                c"string".as_ptr(),
            );
            gtk_drop_down_set_expression(dropdown, expression);
            gtk_drop_down_set_enable_search(dropdown, 1);
            Self(dropdown)
        }
    }

    /// Chama `f` quando a escolha da lista suspensa muda (pelo usuário ou por [`Widget::set_selected`]).
    pub fn on_selected(self, f: impl Fn() + 'static) {
        // SAFETY: `on_notify` tem a assinatura de `notify::selected` (instância, pspec, user_data); o box é liberado pelo GObject.
        unsafe {
            let handler = std::mem::transmute::<
                unsafe extern "C" fn(Ptr, Ptr, Ptr),
                unsafe extern "C" fn(),
            >(on_notify);
            connect::<Click>(self.0, "notify::selected", handler, Box::new(f));
        }
    }

    /// Posição escolhida de uma lista suspensa (`None` se nada estiver escolhido).
    pub fn selected(self) -> Option<usize> {
        // SAFETY: `self` é uma lista suspensa viva.
        let position = unsafe { gtk_drop_down_get_selected(self.0) };
        (position != c_uint::MAX).then_some(position as usize)
    }

    /// Escolhe a posição de uma lista suspensa.
    pub fn set_selected(self, position: usize) {
        // SAFETY: `self` é uma lista suspensa viva; posição fora da lista deixa a escolha vazia.
        unsafe {
            gtk_drop_down_set_selected(self.0, c_uint::try_from(position).unwrap_or(c_uint::MAX))
        };
    }

    /// Leva o foco do teclado a este widget (só vale com o widget já na tela).
    pub fn grab_focus(self) {
        // SAFETY: widget vivo.
        unsafe { gtk_widget_grab_focus(self.0) };
    }

    /// Habilita ou desabilita o widget (desabilitado não recebe cliques e aparece esmaecido).
    pub fn set_sensitive(self, sensitive: bool) {
        // SAFETY: widget vivo.
        unsafe { gtk_widget_set_sensitive(self.0, c_int::from(sensitive)) };
    }

    /// A posição da rolagem vertical de uma área rolável, em px.
    pub fn scroll_position(self) -> f64 {
        // SAFETY: `self` é uma área rolável viva (só `scrolled` as cria); o ajuste pertence a ela.
        unsafe { gtk_adjustment_get_value(gtk_scrolled_window_get_vadjustment(self.0)) }
    }

    /// Leva a rolagem vertical de uma área rolável a `position` px (limitada ao que o conteúdo permite).
    pub fn set_scroll_position(self, position: f64) {
        // SAFETY: idem.
        unsafe { gtk_adjustment_set_value(gtk_scrolled_window_get_vadjustment(self.0), position) };
    }

    /// Área rolável vertical (sem rolagem horizontal) com `child` dentro.
    pub fn scrolled(child: Self) -> Self {
        // SAFETY: cria o widget e entrega `child` a ele, que passa a ser o dono.
        let scroll = unsafe { gtk_scrolled_window_new() };
        // SAFETY: `scroll` e `child.0` são widgets vivos; política 2 = NEVER, 1 = AUTOMATIC.
        unsafe {
            gtk_scrolled_window_set_policy(scroll, 2, 1);
            gtk_scrolled_window_set_child(scroll, child.0);
        }
        Self(scroll)
    }

    /// Área rolável nos dois sentidos (a horizontal só aparece se o conteúdo for mais largo) com `child` dentro.
    pub fn scrolled_grid(child: Self) -> Self {
        let scroll = Self::scrolled_bar(child);
        // SAFETY: `scroll.0` é uma área rolável viva; política 1 = AUTOMATIC.
        unsafe { gtk_scrolled_window_set_policy(scroll.0, 1, 1) };
        scroll
    }

    /// Área rolável vertical com a barra de rolagem sempre visível (não some quando o mouse sai), como a das listas da web.
    pub fn scrolled_bar(child: Self) -> Self {
        let scroll = Self::scrolled(child);
        // SAFETY: `scroll.0` é uma área rolável viva.
        unsafe { gtk_scrolled_window_set_overlay_scrolling(scroll.0, 0) };
        scroll
    }

    /// Liga (`true`) ou desliga (`false`) a rolagem vertical de uma área rolável: desligada, o conteúdo ocupa a altura dada.
    pub fn set_vertical_scroll(self, automatic: bool) {
        // SAFETY: `self` é uma área rolável viva; política 2 = NEVER, 1 = AUTOMATIC.
        unsafe { gtk_scrolled_window_set_policy(self.0, 2, if automatic { 1 } else { 2 }) };
    }

    /// Acrescenta `child` ao fim desta caixa.
    pub fn append(self, child: Self) {
        // SAFETY: `self` é uma caixa viva (os construtores `vbox`/`hbox` são a única origem de caixas), `child` é novo ou solto.
        unsafe { gtk_box_append(self.0, child.0) };
    }

    /// Remove todos os filhos desta caixa.
    pub fn clear(self) {
        loop {
            // SAFETY: `self` é uma caixa viva; cada filho removido é destruído pelo GTK.
            let first = unsafe { gtk_widget_get_first_child(self.0) };
            if first.is_null() {
                break;
            }
            // SAFETY: `first` é filho direto de `self`.
            unsafe { gtk_box_remove(self.0, first) };
        }
    }

    /// Troca o texto de um rótulo.
    pub fn set_text(self, value: &str) {
        let value = text(value);
        // SAFETY: `self` é um rótulo vivo; o GTK copia o texto.
        unsafe { gtk_label_set_text(self.0, value.as_ptr()) };
    }

    /// Quebra o texto do rótulo em várias linhas.
    #[must_use]
    pub fn wrap(self) -> Self {
        // SAFETY: `self` é um rótulo vivo.
        unsafe { gtk_label_set_wrap(self.0, 1) };
        self
    }

    /// Centraliza o texto do rótulo dentro da largura que ele ocupa.
    #[must_use]
    pub fn centered(self) -> Self {
        // SAFETY: `self` é um rótulo vivo.
        unsafe { gtk_label_set_xalign(self.0, 0.5) };
        self
    }

    /// Permite selecionar e copiar o texto do rótulo.
    #[must_use]
    pub fn selectable(self) -> Self {
        // SAFETY: `self` é um rótulo vivo.
        unsafe { gtk_label_set_selectable(self.0, 1) };
        self
    }

    /// Alinha à esquerda o texto de um botão (o padrão do GTK é centralizado) e o faz ocupar a largura do botão; num rótulo,
    /// alinha o texto e o próprio rótulo à esquerda; em outro widget, não faz nada.
    #[must_use]
    pub fn left(self) -> Self {
        // SAFETY: `self` é um widget vivo; só se pede o filho de um botão (cujo filho com texto é um `GtkLabel`) e só se
        // alinha o texto de um `GtkLabel`, depois de checar o tipo.
        unsafe {
            if g_type_check_instance_is_a(self.0, gtk_button_get_type()) != 0 {
                let child = gtk_button_get_child(self.0);
                if !child.is_null() {
                    gtk_label_set_xalign(child, 0.0);
                    gtk_widget_set_hexpand(child, 1);
                }
            } else if g_type_check_instance_is_a(self.0, gtk_label_get_type()) != 0 {
                gtk_label_set_xalign(self.0, 0.0);
                gtk_widget_set_halign(self.0, 1);
            }
        }
        self
    }

    /// Chama `f` quando o botão primário é solto sobre o widget (clique na área toda). Botões filhos tratam o próprio clique.
    pub fn on_press(self, f: impl Fn() + 'static) {
        // SAFETY: o gesto é novo; `on_released` tem a assinatura de `released`; o box é liberado pelo GObject.
        unsafe {
            let gesture = gtk_gesture_click_new();
            let raw = std::mem::transmute::<
                unsafe extern "C" fn(Ptr, c_int, c_double, c_double, Ptr),
                unsafe extern "C" fn(),
            >(on_released);
            connect::<Click>(gesture, "released", raw, Box::new(f));
            gtk_widget_add_controller(self.0, gesture);
        }
    }

    /// Botão sem moldura (a aparência vem do CSS).
    #[must_use]
    pub fn flat(self) -> Self {
        // SAFETY: `self` é um botão vivo.
        unsafe { gtk_button_set_has_frame(self.0, 0) };
        self
    }

    /// Acrescenta a classe CSS `name`.
    #[must_use]
    pub fn class(self, name: &str) -> Self {
        let name = text(name);
        // SAFETY: widget vivo; o GTK copia o nome.
        unsafe { gtk_widget_add_css_class(self.0, name.as_ptr()) };
        self
    }

    /// Tira a classe CSS `name`.
    pub fn remove_class(self, name: &str) {
        let name = text(name);
        // SAFETY: widget vivo; o GTK copia o nome.
        unsafe { gtk_widget_remove_css_class(self.0, name.as_ptr()) };
    }

    /// Cresce para ocupar o espaço livre na horizontal e/ou vertical.
    #[must_use]
    pub fn expand(self, horizontal: bool, vertical: bool) -> Self {
        // SAFETY: widget vivo.
        unsafe {
            gtk_widget_set_hexpand(self.0, c_int::from(horizontal));
            gtk_widget_set_vexpand(self.0, c_int::from(vertical));
        }
        self
    }

    /// Alinhamento horizontal.
    #[must_use]
    pub fn halign(self, align: Align) -> Self {
        // SAFETY: widget vivo.
        unsafe { gtk_widget_set_halign(self.0, align as c_int) };
        self
    }

    /// Alinhamento vertical.
    #[must_use]
    pub fn valign(self, align: Align) -> Self {
        // SAFETY: widget vivo.
        unsafe { gtk_widget_set_valign(self.0, align as c_int) };
        self
    }

    /// Largura mínima em px.
    #[must_use]
    pub fn min_width(self, width: i32) -> Self {
        // SAFETY: widget vivo; -1 deixa a altura livre.
        unsafe { gtk_widget_set_size_request(self.0, width, -1) };
        self
    }

    /// Largura e altura atuais do widget, em px (0 enquanto não foi desenhado).
    pub fn size(self) -> (i32, i32) {
        // SAFETY: widget vivo.
        unsafe { (gtk_widget_get_width(self.0), gtk_widget_get_height(self.0)) }
    }

    /// Altura mínima em px.
    #[must_use]
    pub fn min_height(self, height: i32) -> Self {
        // SAFETY: widget vivo; -1 deixa a largura livre.
        unsafe { gtk_widget_set_size_request(self.0, -1, height) };
        self
    }

    /// Dica que aparece sob o ponteiro.
    #[must_use]
    pub fn tooltip(self, value: &str) -> Self {
        let value = text(value);
        // SAFETY: widget vivo; o GTK copia o texto.
        unsafe { gtk_widget_set_tooltip_text(self.0, value.as_ptr()) };
        self
    }

    /// Mostra ou esconde o widget.
    pub fn set_visible(self, visible: bool) {
        // SAFETY: widget vivo.
        unsafe { gtk_widget_set_visible(self.0, c_int::from(visible)) };
    }
}

/// A janela principal de uma [`Application`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Window(Ptr);

impl Window {
    /// Define o conteúdo da janela.
    pub fn set_child(self, child: Widget) {
        // SAFETY: janela viva; `child` é novo e passa a ser de propriedade da janela.
        unsafe { gtk_window_set_child(self.0, child.0) };
    }

    /// Chama `handler(tecla, modificadores)` a cada tecla pressionada na janela; `true` consome o evento.
    ///
    /// A tecla é o código `GDK_KEY_*` (para letras e dígitos, o próprio caractere ASCII).
    pub fn on_key_press(self, handler: impl Fn(u32, Modifiers) -> bool + 'static) {
        // SAFETY: o controlador é novo; `on_key` tem a assinatura de `key-pressed`; o box é liberado pelo GObject.
        unsafe {
            let controller = gtk_event_controller_key_new();
            let raw = std::mem::transmute::<
                unsafe extern "C" fn(Ptr, c_uint, c_uint, c_uint, Ptr) -> c_int,
                unsafe extern "C" fn(),
            >(on_key);
            connect::<KeyPress>(controller, "key-pressed", raw, Box::new(handler));
            gtk_widget_add_controller(self.0, controller);
        }
    }

    /// Chama `handler(largura, altura, maximizada)` quando a janela vai fechar; o fechamento segue normalmente.
    pub fn on_close(self, handler: impl Fn(i32, i32, bool) + 'static) {
        let raw = unsafe {
            // SAFETY: `on_close` tem a assinatura de `close-request`.
            std::mem::transmute::<unsafe extern "C" fn(Ptr, Ptr) -> c_int, unsafe extern "C" fn()>(
                on_close,
            )
        };
        let handler: Close = Box::new(handler);
        // SAFETY: janela viva; o box é liberado pelo GObject.
        unsafe { connect::<Close>(self.0, "close-request", raw, handler) };
    }

    /// Abre a janela maximizada (chamar antes de [`present`](Self::present)).
    pub fn maximize(self) {
        // SAFETY: janela viva.
        unsafe { gtk_window_maximize(self.0) };
    }

    /// Renderiza a janela, como está na tela, e grava em `path` (PNG). Serve a conferência visual sem ferramenta externa.
    ///
    /// Só funciona com a janela já desenhada (depois de [`present`](Self::present) e de algumas voltas do laço).
    pub fn save_png(self, path: &std::path::Path) -> bool {
        let file = text(&path.to_string_lossy());
        // SAFETY: janela viva e mapeada; cada objeto criado aqui é liberado aqui (o paintable e o snapshot são consumidos;
        // a textura e o nó, soltos ao fim); o renderizador pertence à janela. Viewport nulo = os limites do nó.
        unsafe {
            let (width, height) = (gtk_widget_get_width(self.0), gtk_widget_get_height(self.0));
            if width <= 0 || height <= 0 {
                return false;
            }
            let paintable = gtk_widget_paintable_new(self.0);
            let snapshot = gtk_snapshot_new();
            gdk_paintable_snapshot(paintable, snapshot, f64::from(width), f64::from(height));
            g_object_unref(paintable);
            let node = gtk_snapshot_free_to_node(snapshot);
            if node.is_null() {
                return false;
            }
            let texture =
                gsk_renderer_render_texture(gtk_native_get_renderer(self.0), node, ptr::null());
            gsk_render_node_unref(node);
            if texture.is_null() {
                return false;
            }
            let saved = gdk_texture_save_to_png(texture, file.as_ptr()) != 0;
            g_object_unref(texture);
            saved
        }
    }

    /// Mostra a janela.
    pub fn present(self) {
        // SAFETY: janela viva.
        unsafe { gtk_window_present(self.0) };
    }
}

/// O aplicativo GTK: dono do laço principal.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Application(Ptr);

impl Application {
    /// Cria a janela principal com título e tamanho iniciais.
    pub fn window(self, title: &str, width: i32, height: i32) -> Window {
        let title = text(title);
        // SAFETY: aplicativo vivo (estamos dentro de `activate`); o GTK copia o título.
        unsafe {
            let window = gtk_application_window_new(self.0);
            gtk_window_set_title(window, title.as_ptr());
            gtk_window_set_default_size(window, width, height);
            Window(window)
        }
    }
}

/// Tamanho lógico (largura, altura) do primeiro monitor, em px do GTK (já dividido pela escala); `None` sem monitor.
pub fn monitor_size() -> Option<(i32, i32)> {
    // SAFETY: o display padrão existe depois de `gtk_init`/`activate`; o modelo de monitores pertence ao display e o item
    // devolvido é uma referência nova, liberada aqui.
    unsafe {
        let display = gdk_display_get_default();
        if display.is_null() {
            return None;
        }
        let monitor = g_list_model_get_item(gdk_display_get_monitors(display), 0);
        if monitor.is_null() {
            return None;
        }
        let mut area = [0; 4];
        gdk_monitor_get_geometry(monitor, &raw mut area);
        g_object_unref(monitor);
        Some((area[2], area[3])).filter(|&(w, h)| w > 0 && h > 0)
    }
}

/// Disponibiliza a fonte do arquivo `path` só para este processo (app fonts do fontconfig); nada é instalado.
///
/// Chamar antes de [`run`], para o mapa de fontes do Pango já enxergá-la. Devolve `false` se o arquivo não carregar.
pub fn add_font_file(path: &std::path::Path) -> bool {
    let Ok(file) = CString::new(path.to_string_lossy().as_bytes()) else {
        return false;
    };
    // SAFETY: configuração nula = a atual; a string C vive durante a chamada e o fontconfig a copia.
    unsafe { FcConfigAppFontAddFile(ptr::null_mut(), file.as_ptr()) != 0 }
}

/// O CSS da aplicação: um único provedor, que pode ser recarregado (troca de tema) sem empilhar outro.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stylesheet(Ptr);

impl Stylesheet {
    /// Registra `css` para toda a aplicação (precisa de um display, ou seja, dentro de [`run`]).
    ///
    /// O provedor vive até o fim do processo.
    pub fn install(css: &str) -> Self {
        // SAFETY: o provedor é novo; o display guarda uma referência e a nossa nunca é solta, então o ponteiro vale sempre.
        let provider = unsafe {
            let provider = gtk_css_provider_new();
            gtk_style_context_add_provider_for_display(
                gdk_display_get_default(),
                provider,
                PRIORITY_APPLICATION,
            );
            provider
        };
        let sheet = Self(provider);
        sheet.load(css);
        sheet
    }

    /// Troca o texto do CSS; a interface é reestilizada.
    pub fn load(self, css: &str) {
        let css = text(css);
        // SAFETY: provedor vivo (ver `install`); o GTK copia o texto.
        unsafe { gtk_css_provider_load_from_string(self.0, css.as_ptr()) };
    }
}

/// O sistema pede tema escuro? (`gtk-interface-color-scheme`, GTK 4.20+; antes, `gtk-application-prefer-dark-theme`.)
pub fn system_prefers_dark() -> bool {
    // GtkInterfaceColorScheme: 0 não suportado, 1 padrão, 2 escuro, 3 claro.
    let mut scheme: c_int = 0;
    let mut legacy: c_int = 0;
    // SAFETY: `GtkSettings` existe com display; cada propriedade é um inteiro/booleano de 32 bits e o ponteiro aponta para um
    // `c_int` vivo. Propriedade desconhecida só gera aviso do GLib e deixa o valor como está.
    unsafe {
        let settings = gtk_settings_get_default();
        g_object_get(
            settings,
            c"gtk-interface-color-scheme".as_ptr(),
            &raw mut scheme,
            ptr::null::<c_void>(),
        );
        g_object_get(
            settings,
            c"gtk-application-prefer-dark-theme".as_ptr(),
            &raw mut legacy,
            ptr::null::<c_void>(),
        );
    }
    scheme == 2 || (scheme != 3 && legacy != 0)
}

/// Faz os widgets nativos (barras de rolagem, botões, menus) usarem a variante escura ou clara do tema GTK.
pub fn set_dark_widgets(dark: bool) {
    // SAFETY: `GtkSettings` existe com display; a propriedade é booleana e o argumento variádico é um `c_int`.
    unsafe {
        let settings = gtk_settings_get_default();
        g_object_set(
            settings,
            c"gtk-application-prefer-dark-theme".as_ptr(),
            c_int::from(dark),
            ptr::null::<c_void>(),
        );
    }
}

/// Chama `tick` a cada `interval_ms` na thread principal, até devolver `false`.
///
/// É a ponte de threads de trabalho: elas mandam o resultado por um canal e o `tick` o recolhe.
pub fn every(interval_ms: u32, tick: impl FnMut() -> bool + 'static) {
    let data = Box::into_raw(Box::new(Box::new(tick) as Tick)).cast::<c_void>();
    // SAFETY: `on_tick` tem a assinatura de `GSourceFunc`; `data` é liberado por `drop_source_box::<Tick>`.
    unsafe {
        g_timeout_add_full(
            PRIORITY_DEFAULT,
            interval_ms,
            on_tick,
            data,
            Some(drop_source_box::<Tick>),
        )
    };
}

/// Chama `run` uma única vez, daqui a `delay_ms`, na thread principal.
pub fn after(delay_ms: u32, run: impl FnOnce() + 'static) {
    let mut run = Some(run);
    every(delay_ms, move || {
        if let Some(run) = run.take() {
            run();
        }
        false
    });
}

/// Inicia o aplicativo `app_id` e bloqueia até a última janela fechar. `activate` monta a interface.
///
/// Devolve o código de saída do processo.
pub fn run(app_id: &str, activate: impl Fn(Application) + 'static) -> i32 {
    let id = text(app_id);
    // SAFETY: `id` vive durante a chamada; o GTK copia o texto.
    let app = unsafe { gtk_application_new(id.as_ptr(), 0) };
    let callback: Box<dyn Fn(Ptr)> = Box::new(move |instance| activate(Application(instance)));
    // SAFETY: `activate` tem a assinatura (app, user_data); o box é liberado pelo GObject ao destruir o app.
    unsafe {
        let handler = std::mem::transmute::<unsafe extern "C" fn(Ptr, Ptr), unsafe extern "C" fn()>(
            on_activate,
        );
        connect::<Box<dyn Fn(Ptr)>>(app, "activate", handler, callback);
        // Sem argumentos: o aplicativo não trata a linha de comando (o GTK 4 ignora `argv` nulo).
        let status = g_application_run(app, 0, ptr::null_mut());
        g_object_unref(app);
        status
    }
}

unsafe extern "C" fn on_activate(instance: Ptr, data: Ptr) {
    // SAFETY: `data` é o `Box<Box<dyn Fn(Ptr)>>` entregue em `run`.
    let callback = unsafe { &*data.cast::<Box<dyn Fn(Ptr)>>() };
    guarded("activate", || callback(instance));
}

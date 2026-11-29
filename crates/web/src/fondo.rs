//! Fondo elegible y tema adaptativo (W7).
//!
//! Como se usa:
//! - main.rs monta `<CapaFondo />` una vez, antes del router. Pinta el fondo (predefinido o imagen)
//!   y, al montarse, restaura la eleccion guardada en localStorage (clave "fondo").
//! - Cualquier pantalla puede poner `<SelectorFondo />` (boton "Fondo" con su menu). W1 lo coloca en la
//!   barra superior.
//! - El estado vive en `FondoCtx`. `use_fondo()` lo devuelve y, si todavia no existe, lo crea (en el
//!   propietario raiz, para que lo vean todos) y restaura lo guardado. Por eso el orden de montaje no importa.
//!   Quien quiera leer el tema (por ejemplo una grafica) puede usar `use_fondo().tema.get()`.
//! - Cada cambio de fondo calcula un `Tema` con memoria::tema y lo escribe como variables CSS en :root
//!   (`aplicar_tema`). Ningun color esta fijado aqui: todo sale de memoria::tema o de la imagen.
//!
//! Formato en localStorage: "pre:<id>" para un fondo predefinido, "img:<data-url>" para una imagen subida
//! (reducida a 1920 px como maximo y en JPEG 0.82).

use std::cell::RefCell;
use std::rc::Rc;

use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use memoria::tema::{
    Fondo, Rgb, Tema, fondos_predefinidos, luminancia, tema_para, variables_css, variables_malla,
};
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;
use web_sys::{
    CanvasRenderingContext2d, Element, File, FileReader, HtmlCanvasElement, HtmlElement,
    HtmlImageElement, HtmlInputElement, Storage,
};

/// Clave de localStorage.
const CLAVE_ALMACEN: &str = "fondo";
const PREFIJO_PREDEFINIDO: &str = "pre:";
const PREFIJO_IMAGEN: &str = "img:";
/// Fondo que se usa si no hay nada guardado.
const ID_POR_DEFECTO: &str = "bosque";
/// Lado del lienzo con el que se leen todos los pixeles de una imagen.
const LADO_MUESTRA: u32 = 48;
/// Lado del lienzo mayor del que se sacan los extremos (el mas claro y el mas oscuro) de cada celda.
const LADO_EXTREMOS: u32 = 144;
/// La rejilla de extremos es de 6x6 celdas.
const REJILLA_EXTREMOS: usize = 6;
/// Lado maximo de la imagen que se guarda.
const LADO_MAX_GUARDADO: u32 = 1920;
const CALIDAD_JPEG: f64 = 0.82;
const TIPO_JPEG: &str = "image/jpeg";
const SELECTOR_RAIZ: &str = ".selector-fondo";

const NOTA_CONTRASTE: &str = "El texto cambia de color solo para que siempre se lea bien.";
const AVISO_AJUSTANDO: &str = "Ajustando los colores a tu imagen...";
const AVISO_NO_ES_IMAGEN: &str = "Ese archivo no es una imagen. Se mantiene el fondo anterior.";
const AVISO_NO_ABRE: &str = "No se pudo abrir esa imagen. Se mantiene el fondo anterior.";

// ---------------------------------------------------------------------------------------------
// Logica pura (con pruebas nativas)
// ---------------------------------------------------------------------------------------------

/// Fondo elegido: uno predefinido (por id) o una imagen (data URL).
#[derive(Clone, Debug, PartialEq)]
pub enum FondoActual {
    Predefinido(String),
    Imagen(String),
}

/// Texto que se guarda en localStorage.
fn formato_guardado(actual: &FondoActual) -> String {
    match actual {
        FondoActual::Predefinido(id) => format!("{PREFIJO_PREDEFINIDO}{id}"),
        FondoActual::Imagen(datos) => format!("{PREFIJO_IMAGEN}{datos}"),
    }
}

/// Lee lo guardado. Cualquier otra cosa (vacio, prefijo desconocido) es None.
fn leer_formato(texto: &str) -> Option<FondoActual> {
    if let Some(id) = texto.strip_prefix(PREFIJO_PREDEFINIDO) {
        return (!id.is_empty()).then(|| FondoActual::Predefinido(id.to_string()));
    }
    let datos = texto.strip_prefix(PREFIJO_IMAGEN)?;
    (!datos.is_empty()).then(|| FondoActual::Imagen(datos.to_string()))
}

/// Reduce (ancho, alto) para que el lado mayor no pase de `maximo`, conservando la proporcion.
fn escalar_max(ancho: u32, alto: u32, maximo: u32) -> (u32, u32) {
    if ancho == 0 || alto == 0 {
        return (1, 1);
    }
    let mayor = ancho.max(alto);
    if mayor <= maximo {
        return (ancho, alto);
    }
    let factor = f64::from(maximo) / f64::from(mayor);
    let escala = |v: u32| ((f64::from(v) * factor).round() as u32).max(1);
    (escala(ancho), escala(alto))
}

/// Pixeles RGBA (de get_image_data) a una lista con un lugar por pixel: None si es transparente.
fn pixeles_opcionales(datos: &[u8]) -> Vec<Option<Rgb>> {
    datos
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| (p[3] != 0).then(|| Rgb::new(p[0], p[1], p[2])))
        .collect()
}

/// Pixeles RGBA a colores, sin los de alfa 0.
fn pixeles_a_rgb(datos: &[u8]) -> Vec<Rgb> {
    pixeles_opcionales(datos).into_iter().flatten().collect()
}

/// De una cuadricula de lado x lado pixeles, divide en rejilla x rejilla celdas y devuelve, por celda,
/// el pixel mas oscuro y el mas claro. Entradas incoherentes dan una lista vacia.
fn extremos_por_celda(pixeles: &[Option<Rgb>], lado: usize, rejilla: usize) -> Vec<Rgb> {
    if lado == 0 || rejilla == 0 || pixeles.len() < lado * lado {
        return Vec::new();
    }
    let celda = lado / rejilla;
    if celda == 0 {
        return Vec::new();
    }
    let mut salida = Vec::with_capacity(rejilla * rejilla * 2);
    for cy in 0..rejilla {
        for cx in 0..rejilla {
            let mut oscuro: Option<(f64, Rgb)> = None;
            let mut claro: Option<(f64, Rgb)> = None;
            for y in (cy * celda)..((cy + 1) * celda) {
                for x in (cx * celda)..((cx + 1) * celda) {
                    let Some(color) = pixeles[y * lado + x] else {
                        continue;
                    };
                    let l = luminancia(color);
                    if oscuro.is_none_or(|(m, _)| l < m) {
                        oscuro = Some((l, color));
                    }
                    if claro.is_none_or(|(m, _)| l > m) {
                        claro = Some((l, color));
                    }
                }
            }
            salida.extend(oscuro.map(|(_, c)| c));
            salida.extend(claro.map(|(_, c)| c));
        }
    }
    salida
}

/// Color medio, o None si no hay colores.
fn promedio(colores: &[Rgb]) -> Option<Rgb> {
    if colores.is_empty() {
        return None;
    }
    let n = colores.len() as u64;
    let media = |f: fn(&Rgb) -> u8| {
        let suma: u64 = colores.iter().map(|c| u64::from(f(c))).sum();
        ((suma + n / 2) / n) as u8
    };
    Some(Rgb::new(media(|c| c.r), media(|c| c.g), media(|c| c.b)))
}

/// Valor de la propiedad `background` para el fondo actual. Un id desconocido cae en el primero.
fn css_fondo(actual: &FondoActual, lista: &[Fondo]) -> String {
    match actual {
        FondoActual::Predefinido(id) => lista
            .iter()
            .find(|f| &f.id == id)
            .or_else(|| lista.first())
            .map(|f| f.css.clone())
            .unwrap_or_default(),
        FondoActual::Imagen(datos) => format!("url(\"{datos}\") center / cover no-repeat"),
    }
}

// ---------------------------------------------------------------------------------------------
// Navegador: tema, almacenamiento, lienzos
// ---------------------------------------------------------------------------------------------

/// Escribe las variables del tema (y color-scheme) en el elemento raiz del documento.
pub fn aplicar_tema(t: &Tema) {
    escribir_en_raiz(&variables_css(t));
}

/// Escribe variables CSS en :root. main.css registra las de tema y malla con @property, asi que
/// cambian con transicion.
fn escribir_en_raiz(variables: &[(String, String)]) {
    let Some(raiz) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
        .and_then(|e| e.dyn_into::<HtmlElement>().ok())
    else {
        return;
    };
    let estilo = raiz.style();
    for (nombre, valor) in variables {
        let _ = estilo.set_property(nombre, valor);
    }
}

fn almacen() -> Option<Storage> {
    web_sys::window()?.local_storage().ok()?
}

fn leer_almacen() -> Option<FondoActual> {
    let texto = almacen()?.get_item(CLAVE_ALMACEN).ok()??;
    leer_formato(&texto)
}

/// Guarda; false si no se pudo (cuota llena, modo privado). Nunca rompe.
fn guardar_almacen(actual: &FondoActual) -> bool {
    let Some(a) = almacen() else {
        return false;
    };
    a.set_item(CLAVE_ALMACEN, &formato_guardado(actual)).is_ok()
}

fn borrar_almacen() {
    if let Some(a) = almacen() {
        let _ = a.remove_item(CLAVE_ALMACEN);
    }
}

fn crear_lienzo(ancho: u32, alto: u32) -> Option<(HtmlCanvasElement, CanvasRenderingContext2d)> {
    let lienzo = web_sys::window()?
        .document()?
        .create_element("canvas")
        .ok()?
        .dyn_into::<HtmlCanvasElement>()
        .ok()?;
    lienzo.set_width(ancho);
    lienzo.set_height(alto);
    let g = lienzo
        .get_context("2d")
        .ok()??
        .dyn_into::<CanvasRenderingContext2d>()
        .ok()?;
    Some((lienzo, g))
}

/// Dibuja el recorte (sx, sy, sw, sh) de la imagen en un lienzo de lado x lado y devuelve sus pixeles RGBA.
fn leer_pixeles(
    img: &HtmlImageElement,
    recorte: (f64, f64, f64, f64),
    lado: u32,
) -> Option<Vec<u8>> {
    let (_lienzo, g) = crear_lienzo(lado, lado)?;
    let (sx, sy, sw, sh) = recorte;
    let l = f64::from(lado);
    g.draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        img, sx, sy, sw, sh, 0.0, 0.0, l, l,
    )
    .ok()?;
    Some(g.get_image_data(0.0, 0.0, l, l).ok()?.data().0)
}

/// Version para guardar: lado mayor de 1920 px como maximo, JPEG 0.82. El relleno previo (el color
/// medio de la propia imagen) evita que las zonas transparentes salgan negras.
fn reducir_a_jpeg(img: &HtmlImageElement, relleno: Option<Rgb>) -> Option<String> {
    let (ancho, alto) = escalar_max(img.natural_width(), img.natural_height(), LADO_MAX_GUARDADO);
    let (lienzo, g) = crear_lienzo(ancho, alto)?;
    let (w, h) = (f64::from(ancho), f64::from(alto));
    if let Some(c) = relleno {
        g.set_fill_style_str(&c.hex());
        g.fill_rect(0.0, 0.0, w, h);
    }
    g.draw_image_with_html_image_element_and_dw_and_dh(img, 0.0, 0.0, w, h)
        .ok()?;
    let datos = lienzo
        .to_data_url_with_type_and_encoder_options(TIPO_JPEG, &JsValue::from_f64(CALIDAD_JPEG))
        .ok()?;
    datos.starts_with("data:image/jpeg").then_some(datos)
}

/// Resultado de mirar una imagen: el tema que se lee sobre ella y, si se pidio, su version reducida.
struct Analisis {
    tema: Tema,
    reducida: Option<String>,
}

/// Saca las muestras de color de la imagen entera (todos los pixeles a 48x48 mas los
/// extremos de una rejilla 6x6), calcula el tema y, si `reducir`, la version para guardar.
fn analizar(img: &HtmlImageElement, reducir: bool) -> Option<Analisis> {
    let (ancho, alto) = (img.natural_width(), img.natural_height());
    if ancho == 0 || alto == 0 {
        return None;
    }
    // Se muestrea la imagen entera (no solo lo visible): si cambia la ventana o el telefono gira,
    // cover muestra otras zonas y el contraste sigue garantizado.
    let completa = (0.0, 0.0, f64::from(ancho), f64::from(alto));
    let fino = pixeles_a_rgb(&leer_pixeles(img, completa, LADO_MUESTRA)?);
    if fino.is_empty() {
        return None;
    }
    let grueso = pixeles_opcionales(&leer_pixeles(img, completa, LADO_EXTREMOS)?);
    let mut muestras = fino;
    muestras.extend(extremos_por_celda(
        &grueso,
        LADO_EXTREMOS as usize,
        REJILLA_EXTREMOS,
    ));
    let reducida = if reducir {
        reducir_a_jpeg(img, promedio(&muestras))
    } else {
        None
    };
    Some(Analisis {
        tema: tema_para(&muestras),
        reducida,
    })
}

/// Carga una imagen desde una URL (data URL) y avisa con Some(img) al cargar o None si falla.
fn cargar_imagen(src: &str, al_final: impl FnOnce(Option<HtmlImageElement>) + 'static) {
    let Ok(img) = HtmlImageElement::new() else {
        al_final(None);
        return;
    };
    let pendiente = Rc::new(RefCell::new(Some(al_final)));
    let (p_ok, img_ok) = (Rc::clone(&pendiente), img.clone());
    let al_cargar = Closure::once_into_js(move || {
        let f = p_ok.borrow_mut().take();
        if let Some(f) = f {
            f(Some(img_ok));
        }
    });
    let p_mal = Rc::clone(&pendiente);
    let al_fallar = Closure::once_into_js(move || {
        let f = p_mal.borrow_mut().take();
        if let Some(f) = f {
            f(None);
        }
    });
    img.set_onload(Some(al_cargar.unchecked_ref()));
    img.set_onerror(Some(al_fallar.unchecked_ref()));
    img.set_src(src);
}

// ---------------------------------------------------------------------------------------------
// Contexto
// ---------------------------------------------------------------------------------------------

/// Estado del fondo, compartido por contexto. Es Copy: se puede usar en cualquier closure.
#[derive(Clone, Copy)]
pub struct FondoCtx {
    /// Fondo elegido ahora.
    pub actual: RwSignal<FondoActual>,
    /// Tema calculado para ese fondo (ya escrito en :root).
    pub tema: RwSignal<Tema>,
    /// Mensaje breve para el menu (progreso o error). None: se muestra la nota de contraste.
    pub aviso: RwSignal<Option<String>>,
    predefinidos: StoredValue<Vec<Fondo>>,
    /// Cuenta de elecciones: una imagen que tarda y llega tarde no pisa una eleccion mas nueva.
    version: StoredValue<u64>,
}

impl FondoCtx {
    fn nuevo() -> Self {
        let lista = fondos_predefinidos();
        let tema = lista
            .first()
            .map(|f| tema_para(&f.muestras))
            .unwrap_or_else(|| tema_para(&[]));
        let id = lista
            .first()
            .map(|f| f.id.clone())
            .unwrap_or_else(|| ID_POR_DEFECTO.to_string());
        Self {
            actual: RwSignal::new(FondoActual::Predefinido(id)),
            tema: RwSignal::new(tema),
            aviso: RwSignal::new(None),
            predefinidos: StoredValue::new(lista),
            version: StoredValue::new(0),
        }
    }

    /// Los fondos predefinidos (copia).
    pub fn fondos(&self) -> Vec<Fondo> {
        self.predefinidos.get_value()
    }

    /// Valor de `background` del fondo actual (se lee en reactivo).
    pub fn css_actual(&self) -> String {
        let actual = self.actual.get();
        self.predefinidos.with_value(|l| css_fondo(&actual, l))
    }

    fn nueva_version(&self) -> u64 {
        let v = self.version.get_value() + 1;
        self.version.set_value(v);
        v
    }

    fn es_vigente(&self, v: u64) -> bool {
        self.version.get_value() == v
    }

    /// Escribe el tema en :root y deja todo el estado coherente.
    fn fijar(&self, actual: FondoActual, tema: Tema, guardar: bool) {
        aplicar_tema(&tema);
        if guardar && !guardar_almacen(&actual) {
            borrar_almacen();
        }
        self.tema.set(tema);
        self.aviso.set(None);
        self.actual.set(actual);
    }

    /// Elige un fondo predefinido por id y lo guarda. Un id desconocido no hace nada.
    pub fn elegir_predefinido(&self, id: &str) {
        self.aplicar_predefinido(id, true);
    }

    fn aplicar_predefinido(&self, id: &str, guardar: bool) -> bool {
        let Some(fondo) = self
            .predefinidos
            .with_value(|l| l.iter().find(|f| f.id == id).cloned())
        else {
            return false;
        };
        self.nueva_version();
        let tema = tema_para(&fondo.muestras);
        self.fijar(FondoActual::Predefinido(fondo.id), tema, guardar);
        true
    }

    /// Usa una imagen (data URL): la mira, calcula el tema y la guarda reducida. Si falla, deja el
    /// fondo anterior y avisa en el menu. Con `restaurando` no la vuelve a reducir ni a guardar y, si
    /// falla, vuelve al fondo por defecto.
    fn elegir_imagen(&self, datos: String, restaurando: bool) {
        let version = self.nueva_version();
        if !restaurando {
            self.aviso.set(Some(AVISO_AJUSTANDO.to_string()));
        }
        let this = *self;
        let origen = datos.clone();
        cargar_imagen(&origen, move |img| {
            if !this.es_vigente(version) {
                return;
            }
            let analisis = img.and_then(|i| analizar(&i, !restaurando));
            let Some(analisis) = analisis else {
                this.fallo_imagen(restaurando);
                return;
            };
            let final_ = analisis.reducida.unwrap_or(datos);
            this.fijar(FondoActual::Imagen(final_), analisis.tema, !restaurando);
        });
    }

    fn fallo_imagen(&self, restaurando: bool) {
        if restaurando {
            borrar_almacen();
            self.aplicar_predefinido(ID_POR_DEFECTO, false);
            return;
        }
        self.aviso.set(Some(AVISO_NO_ABRE.to_string()));
    }

    /// Lee un archivo elegido por la persona y lo usa como fondo.
    fn subir_archivo(&self, archivo: File) {
        if !archivo.type_().starts_with("image/") {
            self.aviso.set(Some(AVISO_NO_ES_IMAGEN.to_string()));
            return;
        }
        let Ok(lector) = FileReader::new() else {
            self.aviso.set(Some(AVISO_NO_ABRE.to_string()));
            return;
        };
        let this = *self;
        let lector_ok = lector.clone();
        let al_leer = Closure::once_into_js(move || {
            match lector_ok.result().ok().and_then(|v| v.as_string()) {
                Some(datos) => this.elegir_imagen(datos, false),
                None => this.aviso.set(Some(AVISO_NO_ABRE.to_string())),
            }
        });
        let al_fallar = Closure::once_into_js(move || {
            this.aviso.set(Some(AVISO_NO_ABRE.to_string()));
        });
        lector.set_onload(Some(al_leer.unchecked_ref()));
        lector.set_onerror(Some(al_fallar.unchecked_ref()));
        if lector.read_as_data_url(&archivo).is_err() {
            self.aviso.set(Some(AVISO_NO_ABRE.to_string()));
        }
    }

    /// Restaura lo guardado (o el fondo por defecto) y aplica su tema.
    fn restaurar(&self) {
        match leer_almacen() {
            Some(FondoActual::Imagen(datos)) => {
                self.actual.set(FondoActual::Imagen(datos.clone()));
                self.elegir_imagen(datos, true);
            }
            Some(FondoActual::Predefinido(id)) if self.aplicar_predefinido(&id, false) => {}
            _ => {
                self.aplicar_predefinido(ID_POR_DEFECTO, false);
            }
        }
    }
}

/// Propietario mas alto de la rama actual: el contexto creado ahi lo ven todos los componentes.
fn propietario_raiz() -> Option<Owner> {
    let mut actual = Owner::current()?;
    while let Some(padre) = actual.parent() {
        actual = padre;
    }
    Some(actual)
}

/// Devuelve el contexto del fondo; si no existe todavia lo crea (en el propietario raiz) y restaura
/// lo guardado. CapaFondo y SelectorFondo lo usan, asi que el orden de montaje no importa.
pub fn use_fondo() -> FondoCtx {
    if let Some(ctx) = use_context::<FondoCtx>() {
        return ctx;
    }
    let crear = || {
        let ctx = FondoCtx::nuevo();
        provide_context(ctx);
        ctx.restaurar();
        ctx
    };
    match propietario_raiz() {
        Some(raiz) => raiz.with(crear),
        None => crear(),
    }
}

// ---------------------------------------------------------------------------------------------
// Componentes
// ---------------------------------------------------------------------------------------------

/// Capa fija con el fondo actual. main.rs la monta una vez, antes del router.
#[component]
pub fn CapaFondo() -> impl IntoView {
    let fondo = use_fondo();
    // La ultima imagen se conserva para que se desvanezca al volver a un fondo predefinido.
    let ultima_imagen = RwSignal::new(String::new());
    Effect::new(move |_| match fondo.actual.get() {
        FondoActual::Predefinido(id) => {
            let malla = fondo.predefinidos.with_value(|l| {
                l.iter()
                    .find(|f| f.id == id)
                    .or_else(|| l.first())
                    .and_then(|f| f.malla)
            });
            if let Some(m) = malla {
                escribir_en_raiz(&variables_malla(&m));
            }
        }
        FondoActual::Imagen(datos) => ultima_imagen.set(datos),
    });
    let con_imagen = move || matches!(fondo.actual.get(), FondoActual::Imagen(_));
    let imagen_css = move || {
        let datos = ultima_imagen.get();
        if datos.is_empty() {
            String::new()
        } else {
            format!("url(\"{datos}\")")
        }
    };
    view! {
        <div class="capa-fondo" aria-hidden="true"></div>
        <div class="capa-imagen" class:visible=con_imagen aria-hidden="true" style:background-image=imagen_css></div>
        <div class="capa-velo" aria-hidden="true"></div>
    }
}

fn dentro_del_selector(ev: &web_sys::MouseEvent) -> bool {
    ev.target()
        .and_then(|t| t.dyn_into::<Element>().ok())
        .and_then(|el| el.closest(SELECTOR_RAIZ).ok().flatten())
        .is_some()
}

/// Qué hacer cuando cambia el fondo: cerrar el menú y, si estaba abierto, devolver el foco al botón.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TrasCambiarFondo {
    cerrar: bool,
    enfocar_boton: bool,
}

/// `hubo_cambio` es falso la primera vez que corre el efecto (el fondo no cambió todavía).
fn tras_cambiar_fondo(hubo_cambio: bool, menu_abierto: bool) -> TrasCambiarFondo {
    TrasCambiarFondo {
        cerrar: hubo_cambio,
        enfocar_boton: hubo_cambio && menu_abierto,
    }
}

/// Boton "Fondo" y su menu: 8 fondos predefinidos y subir una imagen propia.
#[component]
pub fn SelectorFondo() -> impl IntoView {
    let fondo = use_fondo();
    let abierto = RwSignal::new(false);
    let boton = NodeRef::<html::Button>::new();
    let entrada = NodeRef::<html::Input>::new();

    // Cierra al elegir (cuando cambia el fondo; si falla una imagen no cambia y se ve el aviso) y
    // devuelve el foco a "Fondo", como Escape.
    Effect::new(move |previo: Option<()>| {
        fondo.actual.track();
        let accion = tras_cambiar_fondo(previo.is_some(), abierto.get_untracked());
        if accion.cerrar {
            abierto.set(false);
        }
        if accion.enfocar_boton
            && let Some(b) = boton.get_untracked()
        {
            let _ = b.focus();
        }
    });

    let fuera = window_event_listener(ev::click, move |ev| {
        if abierto.get_untracked() && !dentro_del_selector(&ev) {
            abierto.set(false);
        }
    });
    let teclas = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "Escape" && abierto.get_untracked() {
            abierto.set(false);
            if let Some(b) = boton.get_untracked() {
                let _ = b.focus();
            }
        }
    });
    on_cleanup(move || {
        fuera.remove();
        teclas.remove();
    });

    let alternar = move |_| {
        if !abierto.get_untracked() {
            fondo.aviso.set(None);
        }
        abierto.update(|a| *a = !*a);
    };

    let al_cambiar = move |ev: web_sys::Event| {
        let Some(campo) = ev
            .target()
            .and_then(|t| t.dyn_into::<HtmlInputElement>().ok())
        else {
            return;
        };
        let archivo = campo.files().and_then(|f| f.get(0));
        campo.set_value("");
        if let Some(archivo) = archivo {
            fondo.subir_archivo(archivo);
        }
    };

    let al_teclear_subir = move |ev: web_sys::KeyboardEvent| {
        if ev.key() == "Enter" || ev.key() == " " {
            ev.prevent_default();
            if let Some(campo) = entrada.get_untracked() {
                campo.click();
            }
        }
    };

    view! {
        <div class="selector-fondo" style="position: relative; display: inline-block;">
            <button
                node_ref=boton
                class="boton boton-secundario"
                type="button"
                aria-haspopup="dialog"
                aria-controls="menu-fondo"
                aria-expanded=move || abierto.get().to_string()
                on:click=alternar
            >
                <svg
                    width="16"
                    height="16"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="1.8"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    aria-hidden="true"
                >
                    <rect x="3" y="4" width="18" height="16" rx="3" />
                    <circle cx="9" cy="10" r="1.6" />
                    <path d="M4 18l5-5 4 4 3-3 4 4" />
                </svg>
                "Fondo"
            </button>
            <Show when=move || abierto.get()>
                <div class="menu-fondo" id="menu-fondo" role="dialog" aria-label="Fondo">
                    <p class="titulo-s">"Fondo"</p>
                    <div class="muestras-fondo">
                        {fondo
                            .fondos()
                            .into_iter()
                            .map(|f| {
                                let id = f.id.clone();
                                let id_clic = f.id.clone();
                                view! {
                                    <button
                                        type="button"
                                        class="muestra-fondo"
                                        style:background=f.css.clone()
                                        aria-label=f.nombre.clone()
                                        title=f.nombre.clone()
                                        aria-pressed=move || {
                                            (fondo.actual.get() == FondoActual::Predefinido(id.clone()))
                                                .to_string()
                                        }
                                        on:click=move |_| fondo.elegir_predefinido(&id_clic)
                                    ></button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <label class="subir-fondo" role="button" tabindex="0" on:keydown=al_teclear_subir>
                        <input node_ref=entrada type="file" accept="image/*" on:change=al_cambiar />
                        <svg
                            width="16"
                            height="16"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1.8"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            aria-hidden="true"
                        >
                            <path d="M12 16V5" />
                            <path d="M7 9l5-5 5 5" />
                            <path d="M4 15v3a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-3" />
                        </svg>
                        <span>"Subir una imagen"</span>
                    </label>
                    <p class="contraste-nota" role="status" aria-live="polite">
                        {move || fondo.aviso.get().unwrap_or_else(|| NOTA_CONTRASTE.to_string())}
                    </p>
                </div>
            </Show>
        </div>
    }
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn al_elegir_un_fondo_el_menu_se_cierra_y_el_foco_vuelve_al_boton() {
        // Al cambiar el fondo con el menú abierto: se cierra y el foco vuelve a "Fondo", como con
        // Escape, para que quien usa teclado no caiga al principio de la página.
        assert_eq!(
            super::tras_cambiar_fondo(true, true),
            super::TrasCambiarFondo { cerrar: true, enfocar_boton: true }
        );
        // Con el menú cerrado (por ejemplo al cargar el fondo guardado) no se toca el foco.
        assert_eq!(
            super::tras_cambiar_fondo(true, false),
            super::TrasCambiarFondo { cerrar: true, enfocar_boton: false }
        );
        // La primera vez que corre el efecto no hubo cambio.
        assert_eq!(
            super::tras_cambiar_fondo(false, true),
            super::TrasCambiarFondo { cerrar: false, enfocar_boton: false }
        );
    }

    #[test]
    fn la_nota_de_contraste_no_habla_de_numeros() {
        assert_eq!(
            super::NOTA_CONTRASTE,
            "El texto cambia de color solo para que siempre se lea bien."
        );
    }

    use super::*;

    fn rgb(r: u8, g: u8, b: u8) -> Rgb {
        Rgb::new(r, g, b)
    }

    #[test]
    fn guardado_predefinido_ida_y_vuelta() {
        let a = FondoActual::Predefinido("niebla".to_string());
        assert_eq!(formato_guardado(&a), "pre:niebla");
        assert_eq!(leer_formato("pre:niebla"), Some(a));
    }

    #[test]
    fn guardado_imagen_ida_y_vuelta() {
        let a = FondoActual::Imagen("data:image/jpeg;base64,AAAA".to_string());
        assert_eq!(formato_guardado(&a), "img:data:image/jpeg;base64,AAAA");
        assert_eq!(leer_formato("img:data:image/jpeg;base64,AAAA"), Some(a));
    }

    #[test]
    fn guardado_invalido_es_none() {
        assert_eq!(leer_formato(""), None);
        assert_eq!(leer_formato("pre:"), None);
        assert_eq!(leer_formato("img:"), None);
        assert_eq!(leer_formato("otro:x"), None);
    }

    #[test]
    fn escalado_respeta_el_maximo_y_la_proporcion() {
        assert_eq!(escalar_max(4000, 2000, 1920), (1920, 960));
        assert_eq!(escalar_max(2000, 4000, 1920), (960, 1920));
        assert_eq!(escalar_max(800, 600, 1920), (800, 600));
        assert_eq!(escalar_max(0, 600, 1920), (1, 1));
        let (w, h) = escalar_max(10000, 1, 1920);
        assert_eq!((w, h), (1920, 1));
    }

    #[test]
    fn pixeles_descarta_alfa_cero() {
        let datos = [10, 20, 30, 255, 1, 2, 3, 0, 40, 50, 60, 128];
        assert_eq!(
            pixeles_a_rgb(&datos),
            vec![rgb(10, 20, 30), rgb(40, 50, 60)]
        );
        assert!(pixeles_a_rgb(&[]).is_empty());
        assert!(pixeles_a_rgb(&[1, 2, 3]).is_empty());
    }

    #[test]
    fn extremos_toma_el_mas_claro_y_el_mas_oscuro_de_cada_celda() {
        // Cuadricula 4x4 con rejilla 2x2: cada celda es de 2x2 pixeles.
        let mut px = vec![Some(rgb(100, 100, 100)); 16];
        px[0] = Some(rgb(0, 0, 0)); // celda arriba izquierda: oscuro
        px[1] = Some(rgb(255, 255, 255)); // misma celda: claro
        let e = extremos_por_celda(&px, 4, 2);
        assert_eq!(e.len(), 8);
        assert!(e.contains(&rgb(0, 0, 0)));
        assert!(e.contains(&rgb(255, 255, 255)));
        assert!(extremos_por_celda(&px, 4, 0).is_empty());
        assert!(extremos_por_celda(&px[..3], 4, 2).is_empty());
        // Los pixeles transparentes (None) no aportan.
        let vacio = vec![None; 16];
        assert!(extremos_por_celda(&vacio, 4, 2).is_empty());
    }

    #[test]
    fn promedio_de_muestras() {
        assert_eq!(
            promedio(&[rgb(0, 0, 0), rgb(100, 200, 50)]),
            Some(rgb(50, 100, 25))
        );
        assert_eq!(promedio(&[]), None);
    }

    #[test]
    fn css_del_fondo_actual() {
        let lista = fondos_predefinidos();
        let niebla = lista
            .iter()
            .find(|f| f.id == "niebla")
            .map(|f| f.css.clone());
        assert_eq!(
            css_fondo(&FondoActual::Predefinido("niebla".to_string()), &lista),
            niebla.unwrap_or_default()
        );
        // Un id desconocido cae en el primero (bosque).
        assert_eq!(
            css_fondo(&FondoActual::Predefinido("no-existe".to_string()), &lista),
            lista[0].css
        );
        let css = css_fondo(
            &FondoActual::Imagen("data:image/jpeg;base64,QQ".to_string()),
            &lista,
        );
        assert_eq!(
            css,
            "url(\"data:image/jpeg;base64,QQ\") center / cover no-repeat"
        );
    }
}

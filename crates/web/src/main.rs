//! Mycelium: onboarding del segundo cerebro (prototipo). App Leptos CSR.

// Los componentes y el estado compartido existen antes de que las paginas los usen (andamio de S0).
// Sin esto, clippy -D warnings falla por props y campos "nunca leidos" mientras se integran los agentes.
#![allow(dead_code)]

mod components;
mod estado;
mod fondo;
mod pages;

use std::time::Duration;

use components::{AppShell, Encabezado};
use estado::EstadoApp;
use leptos::leptos_dom::helpers::set_timeout;
use leptos::prelude::*;
use leptos_meta::{Title, provide_meta_context};
use leptos_router::components::{A, Route, Router, Routes};
use leptos_router::hooks::use_location;
use leptos_router::path;
use pages::{
    Bienvenida, Descuento, Enfriandose, Entrevista, Inicio, Mapa, Permisos, Preguntale, PrimerDia,
    Visita,
};
use wasm_bindgen::JsCast;

/// Lo que va detras del nombre de la pagina en la pestana.
const MARCA: &str = "Mycelium";
/// Titulo de pestana de /visita/<cliente>.
const TITULO_VISITA: &str = "Preparar visita";
/// Titulo de pestana de una ruta que no existe.
const TITULO_NO_ENCONTRADA: &str = "Página no encontrada";
/// Id del indicador de carga que pone index.html mientras baja el WASM.
const ID_CARGANDO: &str = "cargando";
/// Espera entre intentos de mover el foco al titulo (la pagina nueva se pinta justo despues del cambio).
const ESPERA_FOCO_MS: u64 = 80;
/// Selector del titulo de la pagina: el h1 dentro de `main`, no el primer h1 del documento
/// (una barra o un aviso fuera del contenido podria tener otro).
const SELECTOR_TITULO: &str = "main h1";
/// Intentos de buscar el titulo antes de rendirse (cubre paginas que se muestran tras una pausa corta).
const INTENTOS_FOCO: u8 = 8;

/// Nombre de cada pagina para la pestana, por ruta. La clave es la ruta sin barra final.
const TITULOS: [(&str, &str); 9] = [
    ("/", "Bienvenida"),
    ("/entrevista", "Entrevista con Celia"),
    ("/inicio", "Inicio"),
    ("/mapa", "Mapa vivo"),
    ("/permisos", "Permisos"),
    ("/primer-dia", "Tu primer día"),
    ("/enfriandose", "Clientes que se enfrían"),
    ("/descuento", "Decidir un descuento"),
    ("/preguntale", "Pregúntale a tu cerebro"),
];

/// "<Pagina> · Mycelium" para la pestana. Una ruta que no existe lo dice.
/// Una pagina puede poner un titulo mas especifico con su propio `Title` (gana el ultimo montado).
fn titulo_de_ruta(ruta: &str) -> String {
    let limpia = ruta.trim_end_matches('/');
    let limpia = if limpia.is_empty() { "/" } else { limpia };
    let es_visita = limpia
        .strip_prefix("/visita/")
        .is_some_and(|cliente| !cliente.is_empty());
    let pagina = if es_visita {
        TITULO_VISITA
    } else {
        TITULOS
            .iter()
            .find(|(r, _)| *r == limpia)
            .map_or(TITULO_NO_ENCONTRADA, |(_, nombre)| nombre)
    };
    format!("{pagina} · {MARCA}")
}

/// Foco al elemento sin que el navegador salte: el router ya lleva la pagina arriba.
fn enfocar_sin_saltar(el: &web_sys::HtmlElement) {
    let opciones = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&opciones, &"preventScroll".into(), &true.into());
    let funcion = js_sys::Reflect::get(el, &"focus".into())
        .ok()
        .and_then(|f| f.dyn_into::<js_sys::Function>().ok());
    match funcion {
        Some(f) => {
            let _ = f.call1(el, &opciones);
        }
        None => {
            let _ = el.focus();
        }
    }
}

/// Mueve el foco al h1 del contenido de la pagina (con tabindex -1, sin aro) para que un lector de pantalla
/// anuncie la pagina nueva y el teclado siga desde arriba. Si el h1 aun no esta, reintenta.
fn enfocar_titulo(intentos: u8) {
    let titulo = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.query_selector(SELECTOR_TITULO).ok().flatten());
    let Some(titulo) = titulo else {
        if intentos > 1 {
            set_timeout(
                move || enfocar_titulo(intentos - 1),
                Duration::from_millis(ESPERA_FOCO_MS),
            );
        }
        return;
    };
    if !titulo.has_attribute("tabindex") {
        let _ = titulo.set_attribute("tabindex", "-1");
    }
    if let Ok(el) = titulo.dyn_into::<web_sys::HtmlElement>() {
        enfocar_sin_saltar(&el);
    }
}

/// El foco se mueve al titulo solo cuando la ruta cambia: no en la primera carga (`previa` es
/// `None`) ni cuando se repite la misma ruta.
fn debe_enfocar(previa: Option<&str>, actual: &str) -> bool {
    previa.is_some_and(|p| p != actual)
}

/// Pestana con el nombre de la pagina y foco al h1 en cada cambio de ruta (no en la primera carga,
/// ni al cambiar solo la consulta, como `?q=` en /preguntale). Va dentro del Router y antes de Routes.
#[component]
fn GestorRuta() -> impl IntoView {
    let pathname = use_location().pathname;
    Effect::new(move |previa: Option<String>| {
        let ruta = pathname.get();
        if debe_enfocar(previa.as_deref(), &ruta) {
            set_timeout(
                move || enfocar_titulo(INTENTOS_FOCO),
                Duration::from_millis(ESPERA_FOCO_MS),
            );
        }
        ruta
    });
    view! { <Title text=move || titulo_de_ruta(&pathname.get()) /> }
}

/// Pagina 404 amable: dice que la ruta no existe y lleva a Inicio.
#[component]
fn NoEncontrada() -> impl IntoView {
    view! {
        <AppShell>
            <Encabezado
                etiqueta="Error 404".to_string()
                titulo="Esta página no existe".to_string()
                bajada="Puede que el enlace esté mal escrito o que la página ya no esté. Vuelve a Inicio y sigue desde ahí."
                    .to_string()
            />
            <div class="fila-h">
                <A href="/inicio" attr:class="boton boton-primario">
                    "Ir a Inicio"
                </A>
                <A href="/" attr:class="boton boton-secundario">
                    "Volver a la bienvenida"
                </A>
            </div>
        </AppShell>
    }
}

#[component]
fn App() -> impl IntoView {
    provide_meta_context();
    let estado = EstadoApp::nuevo();
    provide_context(estado);
    estado.activar_persistencia();
    view! {
        <Title text=MARCA />
        <fondo::CapaFondo />
        <Router>
            <GestorRuta />
            <Routes fallback=NoEncontrada>
                <Route path=path!("/") view=Bienvenida />
                <Route path=path!("/entrevista") view=Entrevista />
                <Route path=path!("/inicio") view=Inicio />
                <Route path=path!("/mapa") view=Mapa />
                <Route path=path!("/permisos") view=Permisos />
                <Route path=path!("/primer-dia") view=PrimerDia />
                <Route path=path!("/enfriandose") view=Enfriandose />
                <Route path=path!("/visita/:cliente") view=Visita />
                <Route path=path!("/descuento") view=Descuento />
                <Route path=path!("/preguntale") view=Preguntale />
            </Routes>
        </Router>
    }
}

/// Quita el indicador de carga de index.html: la app ya esta montada.
fn quitar_cargando() {
    let cargando = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.get_element_by_id(ID_CARGANDO));
    if let Some(el) = cargando {
        el.remove();
    }
}

fn main() {
    console_error_panic_hook::set_once();
    leptos::mount::mount_to_body(App);
    quitar_cargando();
}

#[cfg(test)]
mod tests {
    use super::*;

    const RAYA: char = '\u{2014}';

    #[test]
    fn cada_ruta_pone_su_nombre_y_la_marca() {
        let casos = [
            ("/", "Bienvenida · Mycelium"),
            ("/entrevista", "Entrevista con Celia · Mycelium"),
            ("/inicio", "Inicio · Mycelium"),
            ("/mapa", "Mapa vivo · Mycelium"),
            ("/permisos", "Permisos · Mycelium"),
            ("/primer-dia", "Tu primer día · Mycelium"),
            ("/enfriandose", "Clientes que se enfrían · Mycelium"),
            ("/descuento", "Decidir un descuento · Mycelium"),
            ("/preguntale", "Pregúntale a tu cerebro · Mycelium"),
        ];
        for (ruta, titulo) in casos {
            assert_eq!(titulo_de_ruta(ruta), titulo, "ruta {ruta}");
        }
    }

    #[test]
    fn el_foco_solo_se_mueve_al_cambiar_de_ruta() {
        assert!(!debe_enfocar(None, "/inicio"), "primera carga");
        assert!(!debe_enfocar(Some("/inicio"), "/inicio"), "misma ruta");
        assert!(debe_enfocar(Some("/inicio"), "/mapa"), "ruta nueva");
        assert!(debe_enfocar(Some("/"), "/inicio"));
        assert!(debe_enfocar(Some("/visita/a"), "/visita/b"));
    }

    #[test]
    fn la_visita_de_cualquier_cliente_se_llama_preparar_visita() {
        assert_eq!(
            titulo_de_ruta("/visita/casa-verde"),
            "Preparar visita · Mycelium"
        );
    }

    #[test]
    fn la_barra_final_no_cambia_el_titulo() {
        assert_eq!(titulo_de_ruta("/mapa/"), titulo_de_ruta("/mapa"));
        assert_eq!(titulo_de_ruta(""), titulo_de_ruta("/"));
    }

    #[test]
    fn una_ruta_que_no_existe_lo_dice() {
        for ruta in ["/nada", "/mapa/otra", "/visita", "/entrevistas"] {
            assert_eq!(
                titulo_de_ruta(ruta),
                "Página no encontrada · Mycelium",
                "ruta {ruta}"
            );
        }
    }

    #[test]
    fn los_titulos_no_tienen_raya_larga_y_terminan_en_la_marca() {
        for (ruta, _) in TITULOS {
            let t = titulo_de_ruta(ruta);
            assert!(!t.contains(RAYA), "{t}");
            assert!(t.ends_with(" · Mycelium"), "{t}");
        }
    }
}

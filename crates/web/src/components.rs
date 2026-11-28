//! Componentes compartidos. STUB: lo implementa W1 (las firmas son contrato).

use leptos::prelude::*;
use memoria::model::{Accion, Cita, Tono};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variante {
    Primario,
    Secundario,
    Fantasma,
}

// STUB: lo implementa W1
#[component]
pub fn AppShell(children: Children) -> impl IntoView {
    view! {
        <div class="app">
            <main class="principal">
                <div class="contenido">{children()}</div>
            </main>
        </div>
    }
}

// STUB: lo implementa W1
#[component]
pub fn Encabezado(
    etiqueta: String,
    titulo: String,
    #[prop(optional)] bajada: Option<String>,
) -> impl IntoView {
    view! {
        <header class="encabezado">
            <span class="etiqueta">{etiqueta}</span>
            <h1 class="titulo-xl">{titulo}</h1>
            {bajada.map(|b| view! { <p class="bajada">{b}</p> })}
        </header>
    }
}

// STUB: lo implementa W1
#[component]
pub fn Tarjeta(#[prop(optional)] titulo: Option<String>, children: Children) -> impl IntoView {
    view! {
        <section class="tarjeta">
            {titulo.map(|t| view! { <h2 class="titulo-m">{t}</h2> })}
            {children()}
        </section>
    }
}

// STUB: lo implementa W1
#[component]
pub fn Etiqueta(texto: String) -> impl IntoView {
    view! { <span class="etiqueta">{texto}</span> }
}

// STUB: lo implementa W1
#[component]
pub fn Boton(texto: String, variante: Variante, al_hacer_clic: Callback<()>) -> impl IntoView {
    let clase = match variante {
        Variante::Primario => "boton boton-primario",
        Variante::Secundario => "boton boton-secundario",
        Variante::Fantasma => "boton boton-fantasma",
    };
    view! {
        <button class=clase on:click=move |_| al_hacer_clic.run(())>
            {texto}
        </button>
    }
}

// STUB: lo implementa W1
#[component]
pub fn Estado(texto: String, tono: Tono) -> impl IntoView {
    let clase = match tono {
        Tono::Bien => "estado estado-bien",
        Tono::Atencion => "estado estado-atencion",
        Tono::Riesgo => "estado estado-riesgo",
        Tono::Neutro => "estado",
    };
    view! { <span class=clase>{texto}</span> }
}

// STUB: lo implementa W1
#[component]
pub fn ChipFuente(cita: Cita) -> impl IntoView {
    view! { <span class="chip-fuente">{cita.ubicacion}</span> }
}

// STUB: lo implementa W1
#[component]
pub fn DeDondeSalio(citas: Vec<Cita>) -> impl IntoView {
    view! {
        <div class="fuentes">
            {citas.into_iter().map(|c| view! { <ChipFuente cita=c /> }).collect_view()}
        </div>
    }
}

// STUB: lo implementa W1
#[component]
pub fn PanelAprobacion(
    accion: Accion,
    al_aprobar: Callback<String>,
    al_descartar: Callback<String>,
    al_cerrar: Callback<()>,
) -> impl IntoView {
    let id_aprobar = accion.id.clone();
    let id_descartar = accion.id.clone();
    view! {
        <div class="panel">
            <h3 class="titulo-s">{accion.asunto}</h3>
            <p class="borrador">{accion.cuerpo}</p>
            <button class="boton boton-primario" on:click=move |_| al_aprobar.run(id_aprobar.clone())>
                "Aprobar"
            </button>
            <button class="boton boton-secundario" on:click=move |_| al_descartar.run(id_descartar.clone())>
                "Descartar"
            </button>
            <button class="boton boton-fantasma" on:click=move |_| al_cerrar.run(())>
                "Cerrar"
            </button>
        </div>
    }
}

// STUB: lo implementa W1
#[component]
pub fn Avatar(nombre: String, agente: bool) -> impl IntoView {
    let clase = if agente {
        "avatar avatar-agente"
    } else {
        "avatar"
    };
    let inicial = nombre.chars().next().map(String::from).unwrap_or_default();
    view! { <span class=clase>{inicial}</span> }
}

// STUB: lo implementa W1
#[component]
pub fn Fila(titulo: String, subtitulo: String, children: Children) -> impl IntoView {
    view! {
        <div class="fila">
            <div class="fila-cuerpo">
                <span class="fila-titulo">{titulo}</span>
                <span class="fila-sub">{subtitulo}</span>
            </div>
            {children()}
        </div>
    }
}

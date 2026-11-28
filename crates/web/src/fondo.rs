//! Fondo elegible y tema adaptativo. STUB: lo implementa W7 (ver docs/CONTRATOS.md).

use leptos::prelude::*;

/// Capa fija con el fondo actual. main.rs la monta una vez.
#[component]
pub fn CapaFondo() -> impl IntoView {
    view! { <div class="capa-fondo"></div> }
}

/// Botón y menú para elegir o subir un fondo.
#[component]
pub fn SelectorFondo() -> impl IntoView {
    view! { <button class="boton boton-secundario" type="button">"Fondo"</button> }
}

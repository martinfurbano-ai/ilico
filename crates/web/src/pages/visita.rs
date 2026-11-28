//! Pantalla Preparar visita. STUB: lo implementa W5.

use crate::components::{AppShell, Encabezado, Tarjeta};
use leptos::prelude::*;
use leptos_router::hooks::use_params_map;

#[component]
pub fn Visita() -> impl IntoView {
    let params = use_params_map();
    let cliente = move || params.read().get("cliente").unwrap_or_default();
    view! {
        <AppShell>
            <Encabezado etiqueta="Preparar visita".to_string() titulo="Preparar visita".to_string() bajada="Brief del cliente".to_string() />
            <Tarjeta>
                <p class="texto">{move || format!("Cliente: {}", cliente())}</p>
            </Tarjeta>
        </AppShell>
    }
}

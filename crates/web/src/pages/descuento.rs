//! Pantalla Decidir un descuento. STUB: lo implementa W5.

use crate::components::{AppShell, Encabezado};
use leptos::prelude::*;

#[component]
pub fn Descuento() -> impl IntoView {
    view! {
        <AppShell>
            <Encabezado etiqueta="Decidir un descuento".to_string() titulo="Decidir un descuento".to_string() bajada="Cartera, política e historia".to_string() />
        </AppShell>
    }
}

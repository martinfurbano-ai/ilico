//! /inicio: el Home de Mycelium para Sofía. STUB: lo implementa W6.

use crate::components::{AppShell, Encabezado};
use leptos::prelude::*;

#[component]
pub fn Inicio() -> impl IntoView {
    view! {
        <AppShell>
            <Encabezado etiqueta="Inicio".to_string() titulo="Buenas tardes, Sofía".to_string() />
        </AppShell>
    }
}

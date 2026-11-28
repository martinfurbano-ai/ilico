//! Pantalla Entrevista. STUB: lo implementa W2.

use crate::components::{AppShell, Encabezado};
use leptos::prelude::*;

#[component]
pub fn Entrevista() -> impl IntoView {
    view! {
        <AppShell>
            <Encabezado etiqueta="Entrevista".to_string() titulo="Entrevista".to_string() bajada="Cinco preguntas".to_string() />
        </AppShell>
    }
}

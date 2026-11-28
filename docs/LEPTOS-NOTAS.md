# Notas de Leptos 0.8.23 para los agentes

Todo lo de abajo compila en este repo (leptos 0.8.23, leptos_router 0.8.17, leptos_meta 0.8.7, feature csr). Los ejemplos se compilaron con `cargo clippy -p web --target wasm32-unknown-unknown -- -D warnings` en un archivo temporal que luego se borró. Los errores de la última sección salieron de verdad del compilador.

Imports habituales:

```rust
use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::{use_navigate, use_params_map};
use crate::components::{AppShell, Boton, Encabezado, Tarjeta, Variante};
use crate::estado::EstadoApp;
```

## 1. Componente con props (String, Option, Vec, Callback, children)

```rust
#[component]
pub fn ListaClientes(
    titulo: String,
    #[prop(optional)] bajada: Option<String>,
    clientes: Vec<Cliente>,
    al_elegir: Callback<String>,
    children: Children,
) -> impl IntoView {
    view! {
        <Tarjeta titulo=titulo>
            {bajada.map(|b| view! { <p class="texto-2">{b}</p> })}
            <For
                each=move || clientes.clone()
                key=|c| c.id.clone()
                children=move |c| {
                    let id = c.id.clone();
                    view! {
                        <button class="fila" on:click=move |_| al_elegir.run(id.clone())>
                            {c.nombre}
                        </button>
                    }
                }
            />
            {children()}
        </Tarjeta>
    }
}
```

Reglas que se comprobaron:
- Los `String` se pasan como `String`: `titulo="Hola".to_string()`. Un literal `"Hola"` no compila.
- Un prop `#[prop(optional)] x: Option<String>` se OMITE o se pasa con el valor interior: `bajada="texto".to_string()`. No pases `Some(..)` ni `None`: `titulo=None` da "expected String, found Option". Omítelo.
- `Callback<T>`: se crea con `Callback::new(move |valor| ...)` y se llama con `.run(valor)`. Es `Copy`, se puede usar dentro de varios closures sin clonar.
- `children: Children` se llama como `{children()}`.
- `<For each key children>`: `each` devuelve un Vec (o iterable), `key` una clave única y estable (el id).

Uso de ese componente:

```rust
<ListaClientes
    titulo="Clientes".to_string()
    clientes=lista
    al_elegir=Callback::new(move |id: String| { /* ... */ })
>
    <p>"Contenido hijo"</p>
</ListaClientes>
```

## 2. Signals, Memo, Show, eventos y clases condicionales

```rust
#[component]
pub fn Contador() -> impl IntoView {
    let texto = RwSignal::new(String::new());
    let (veces, set_veces) = signal(0u32);
    let largo = Memo::new(move |_| texto.get().chars().count());
    let navegar = use_navigate();
    let ir_al_mapa = Callback::new(move |_| navegar("/mapa", Default::default()));
    let vacio = move || texto.with(|t| t.is_empty());
    view! {
        <input
            class="campo"
            prop:value=move || texto.get()
            on:input=move |ev| texto.set(event_target_value(&ev))
            on:keydown=move |ev| {
                if ev.key() == "Enter" {
                    set_veces.update(|n| *n += 1);
                }
            }
        />
        <p class:texto-3=vacio class:texto-2=move || !vacio()>
            {move || format!("{} letras, {} veces", largo.get(), veces.get())}
        </p>
        <Show when=move || !vacio() fallback=|| view! { <p>"Escribe algo"</p> }>
            <Boton
                texto="Ir a mapa".to_string()
                variante=Variante::Primario
                al_hacer_clic=ir_al_mapa
            />
        </Show>
        <A href="/permisos">"Permisos"</A>
        <button class=move || if vacio() { "boton boton-fantasma" } else { "boton boton-primario" }>
            "Enviar"
        </button>
    }
}
```

- `RwSignal::new(v)` es lectura y escritura en uno, y es `Copy`. `signal(v)` da `(lectura, escritura)`.
- Leer: `.get()` (clona) o `.with(|v| ...)` (sin clonar). Escribir: `.set(v)` o `.update(|v| ...)`.
- `Memo::new(move |_| ...)` para valores derivados que se leen varias veces.
- `on:input`: `event_target_value(&ev)` devuelve el texto. `on:keydown`: `ev.key() == "Enter"`. Para que el input se pueda vaciar desde código usa `prop:value=move || ...` junto con `on:input`.
- Clases: `class:nombre=cond` (una clase por condición, `cond` es un closure o bool) o `class=move || if .. {"a"} else {"b"}`. Los nombres de clase con guion (`texto-3`) funcionan en `class:`.
- `<A href="/ruta">` del router navega sin recargar. `use_navigate()` devuelve una función: `navegar("/mapa", Default::default())`.

## 3. Parámetro de ruta (/visita/:cliente) y contexto global

```rust
#[component]
pub fn VisitaEjemplo() -> impl IntoView {
    let params = use_params_map();
    let cliente_id = move || params.read().get("cliente").unwrap_or_default();
    let estado = EstadoApp::usar();
    let nombre = move || {
        estado.corpus.with_value(|c| {
            c.clientes
                .iter()
                .find(|x| x.id == cliente_id())
                .map(|x| x.nombre.clone())
        })
    };
    view! {
        <AppShell>
            <Encabezado etiqueta="Visita".to_string() titulo=nombre().unwrap_or_default() />
        </AppShell>
    }
}
```

- El estado global es `EstadoApp` (`crates/web/src/estado.rs`), ya entregado con `provide_context` en `main.rs`. `EstadoApp::usar()` es un atajo de `use_context`/`expect_context::<EstadoApp>()`. Todos sus campos son signals o `StoredValue`, así que el struct es `Copy`.
- Campos: `corpus` (StoredValue, lee con `.with_value(|c| ...)`), `reglas`, `respuestas`, `fuentes_conectadas`, `acciones_aprobadas`, `acciones_descartadas` (RwSignal).
- Para añadir a una lista sin tocar la anterior fuera del signal:

```rust
pub fn aprobar_accion(estado: EstadoApp, id: String) {
    estado.acciones_aprobadas.update(|v| {
        if !v.contains(&id) {
            v.push(id);
        }
    });
}
```

- Para el título de la pestaña: `<Title text="..." />` de `leptos_meta` (ya hay un `provide_meta_context` en `main.rs`).
- La pantalla de /visita/:cliente ya existe como stub en `pages/visita.rs` con `use_params_map`.

## 4. Llamar al motor (memoria) desde una página

`memoria` es Rust puro. Se llama dentro de un closure reactivo o de un Memo, con el corpus del estado:

```rust
let estado = EstadoApp::usar();
let hallazgos = Memo::new(move |_| {
    estado
        .corpus
        .with_value(|c| memoria::motor::hallazgos_primer_dia(c, memoria::fecha::HOY))
});
```

## 5. Errores típicos (reales, del compilador de este repo) y arreglo

1. `expected String, found &str` en un prop. Arreglo: `etiqueta="Hola".to_string()`.
2. `expected String, found Option<_>` al pasar `titulo=None`. Arreglo: omite el prop (es opcional) o pásalo como `String`.
3. `expected a closure that implements the Fn trait, but this closure only implements FnOnce` dentro de `<Show>` o un closure reactivo. Causa: movieron un valor (`navegar` de `use_navigate`, o un `Vec`) fuera del entorno. Arreglo: crea fuera el `Callback::new(...)` (es `Copy`) y úsalo dentro; o `clone()` el `Vec` dentro del closure: `let clientes = clientes.clone();`. Mismo error con `FnMut` si haces `clientes.into_iter()` dentro de `move ||`: usa `clientes.clone().into_iter()` o `<For each=move || clientes.clone() .../>`.
4. `cannot add {integer} to RwSignal<{integer}>`. Un signal no es un número: lee con `.get()`. En la vista, `{n}` se muestra directo pero `{n + 1}` no: usa `{move || n.get() + 1}`.
5. clippy `-D warnings` con "never read" o "never used" en props y campos mientras una pantalla aún no usa un componente: `main.rs` ya tiene `#![allow(dead_code)]` por eso. No lo quites.

## 6. Compilar y publicar (para quien lo necesite)

- Comprobar: `CARGO_TARGET_DIR=target/agentes/<id> cargo clippy -p web --target wasm32-unknown-unknown -- -D warnings`.
- Build completo: en `crates/web`, `CARGO_TARGET_DIR=<ruta absoluta> trunk build --release`. En index.html el enlace de Rust lleva `data-wasm-opt-params="--all-features"`: sin él, wasm-opt falla con "memory.copy operations require bulk memory operations" (Rust 1.100 genera bulk memory). No lo quites.
- Probar a mano: servir `crates/web/dist` con cualquier servidor estático y abrir `/`. Las rutas profundas (`/mapa`) solo funcionan con fallback a index.html (en producción lo hace wrangler.jsonc con `single-page-application`; con un servidor estático simple hay que abrir `/` y navegar desde ahí).

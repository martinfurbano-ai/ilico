# Ilico

**Ilico** (del latín, "al instante") es el onboarding de Mycelium que lleva a una persona nueva de su primera entrada a resolver algo concreto en minutos. Dentro de la interfaz la marca es Mycelium: el prototipo es el onboarding de Mycelium, no un producto aparte.

Entrada al Hackathon 30X, reto de Mycelium "Comienza con tu segundo cerebro". Hecho en Rust, compilado a WebAssembly y publicado como sitio estático en Cloudflare.

- Demo: https://ilico-segundo-cerebro.martinfurbano.workers.dev
- Pitch (2:25): https://ilico-pitch.martinfurbano.workers.dev

## El problema y la propuesta

1. Una empresa ya tiene el conocimiento: miles de correos, archivos y reuniones.
2. La persona que entra no sabe dónde vive cada cosa ni quién puede verla.
3. Su primer mes se va en preguntar, y casi nada de lo que aprende queda guardado.
4. Ilico convierte el primer día en cinco preguntas, un mapa vivo y tres hallazgos con su fuente exacta.
5. Todo lo aprendido queda en archivos markdown que cualquier segundo cerebro puede leer.

## Cómo se ve el recorrido

El prototipo sigue a Sofía Mejía, jefa de ventas de Andina Alimentos. Laura, la fundadora, ya conectó las fuentes. Celia, la jefa de gabinete de Mycelium, la recibe. Fecha del demo: lunes 23 de noviembre de 2026.

### Recorrido de Sofía

| Ruta | Qué pasa | Qué resuelve |
|---|---|---|
| `/` | Celia saluda a Sofía. Se elige el fondo, o se sube una foto propia. | Que el espacio se sienta suyo desde el primer segundo. |
| `/entrevista` | Cinco preguntas con opciones rápidas y texto libre. A un lado, el mapa crece en vivo. | Qué decide, con quién trabaja, qué herramientas usa, qué le quita tiempo y qué no debe ver nadie fuera de ventas. Zoom queda pendiente con "Conectar Zoom". |
| `/mapa` | Mapa vivo de dónde vive cada dato, con los conteos de la empresa y lo que es de ventas. | Dónde está cada cosa: precios en Drive, cartera en Finanzas, entregas en Slack, decisiones en las actas. |
| `/permisos` | La frontera entre áreas. Celia propone, Amanita revisa y deja registro, el dueño del dato dice sí. | Qué comparte Finanzas con Ventas: cartera por cliente (completo), márgenes (solo rango), nómina (nunca). El botón "Mandar a la Bandeja de Martín" simula su sí. |
| `/primer-dia` | Tres hallazgos con su fuente y una acción cada uno. Luego, los archivos que se guardaron en el cerebro. | Lo que el equipo ya sabía y Sofía no: Hotel Casa Verde compara proveedores hasta el 4 de diciembre, Café Altura pide 8 % pero debe $18.400.000, Hostal La Ceiba no responde. |
| `/inicio` | El Home de Mycelium para Sofía: KPIs de ventas, Bandeja "Esto espera tu sí" y "Hoy". | Dejar el onboarding y entrar al trabajo real, con los borradores que salieron del recorrido. |

### Los casos de todos los días

| Ruta | Pregunta que responde | Qué entrega |
|---|---|---|
| `/enfriandose` | "¿Qué clientes no han respondido en dos semanas?" | Lista con días en silencio, última señal, por qué importa, siguiente paso y un borrador por cliente en su canal. El umbral se elige (una o dos semanas). |
| `/visita/:cliente` | "Prepárame la visita a Hotel Casa Verde." | Quién decide, etapa y valor, qué compran, lo conversado, lo ofrecido, el plazo, el riesgo y qué proponer, con fuentes. |
| `/descuento` | "¿Puedo darle 8 % a Café Altura?" | Cruza cartera, lista de precios, decisión del comité y el correo del cliente. Recomienda no dar 8 %, y ofrecer 5 % si paga la factura vencida esta semana. La aprobación va a la Bandeja de Finanzas. Si en `/permisos` la cartera quedó en "Nunca", la respuesta lo dice y no muestra montos. |
| `/preguntale` | Caja libre con sugerencias. | Responde desde el corpus, con fuente. Si no sabe, lo dice y ofrece preguntarle a Morel. |

## Arquitectura

Workspace de Rust con dos crates. No hay backend: el navegador carga el WebAssembly y todo corre ahí.

```
  Navegador
  +------------------------------------------------------------+
  |  crates/web  (Leptos 0.8 CSR -> WebAssembly)               |
  |    router -> páginas -> componentes de vidrio              |
  |    estado de la sesión (señales de Leptos)                 |
  |    fondo.rs: elige o lee la imagen y aplica el tema        |
  |        |                                                   |
  |        v  llama funciones puras                            |
  |  crates/memoria  (lógica pura, sin web, pruebas nativas)   |
  |    corpus  -> datos ficticios de Andina Alimentos          |
  |    motor   -> hallazgos, casos, mapa, Pregúntale           |
  |    permisos-> reglas entre áreas y registro de Amanita     |
  |    cerebro -> archivos markdown del onboarding             |
  |    tema    -> contraste WCAG y variables CSS               |
  +------------------------------------------------------------+
        ^
        |  assets estáticos (index.html, .wasm, .js, .css)
  Cloudflare Worker (wrangler, "single-page-application")
```

- **crates/memoria**: lógica pura. Cada función recibe referencias y devuelve datos nuevos, sin mutar la entrada. Se prueba en nativo, sin navegador.
- **crates/web**: la interfaz en Leptos 0.8 (renderizado en el cliente), compilada a WebAssembly con trunk. Una página por archivo en `src/pages`.
- **Publicación**: `wrangler.jsonc` sirve `crates/web/dist` como assets estáticos de un Cloudflare Worker, con las rutas resueltas por la app.

### Los cinco módulos de memoria

| Módulo | Qué hace |
|---|---|
| `corpus` | Los datos ficticios: personas, clientes, correos, llamadas, facturas, pedidos, decisiones y documentos. |
| `motor` | Hallazgos del primer día, clientes que se enfrían, brief de visita, evaluación de descuento, mapa, Bandeja y respuestas a preguntas. |
| `permisos` | Reglas "de un área a otra, qué dato, qué nivel" (Completo, Solo resumen, Nunca) y el registro que deja Amanita. |
| `cerebro` | `archivos_onboarding`: arma los archivos markdown a partir de las respuestas, las fuentes conectadas y los permisos. |
| `tema` | El tema adaptativo: calcula colores legibles para cualquier fondo. |

### Cada respuesta cita su fuente, y el motor no inventa

Nada de lo que se muestra está escrito a mano. Los días de silencio salen de las fechas, la deuda sale de las facturas y cada cita apunta a un registro real del corpus, con su ubicación ("Drive > Ventas > Lista de precios 2026", "Llamada con Paula, 23 de noviembre (minuto 14)").

`motor::preguntar` prueba una lista fija de nueve intenciones, en orden. La primera que reconoce la pregunta responde, con fuentes. Si ninguna la reconoce, la respuesta trae `sabe = false` y dice: "No encuentro eso en el cerebro de Andina Alimentos, así que no te voy a inventar una respuesta." Además, ofrece derivar a Morel. No hay un modelo de lenguaje detrás: el prototipo no puede alucinar.

### Tema adaptativo

El usuario puede elegir uno de ocho fondos o subir su propia imagen. La interfaz se recalcula para leerse sobre él. La lógica vive en `memoria::tema`, con pruebas nativas:

- **Contraste WCAG calculado.** De la imagen se toman muestras (cada píxel de una versión reducida a 48x48, más una rejilla). El vidrio se compone sobre cada muestra y su opacidad sube hasta que la tinta alcanza 7:1 y la tinta secundaria 4,5:1 contra el peor caso. Los colores de estado y de gráficos se corrigen a 3:1 como mínimo, conservando su tono. Si no alcanza, el color llega a blanco o negro: el mínimo nunca baja.
- **Acento que resalta.** El acento se elige entre una lista corta como el color más lejano en tono al del fondo, así que nunca se pierde en él. Su tinta cumple 4,5:1.
- **Malla de fondo animada.** Los fondos predefinidos son una malla de manchas de color cuyas variables CSS están registradas con `@property` (colores, porcentajes y números). Al cambiar de fondo, el navegador interpola esas variables y un fondo se transforma en otro, en lugar de saltar.
- **Todo color sale de una variable** (`--tinta`, `--acento`, `--bien`, `--riesgo`, `--serie-1..4`...). No hay colores fijos en el código de las páginas. La imagen subida se guarda reducida en el `localStorage` del navegador y se restaura al abrir.

## Viabilidad de implementación

- **Archivos que un segundo cerebro ya lee.** `cerebro::archivos_onboarding` devuelve nueve archivos markdown con frontmatter YAML: `CLAUDE.md` (Yo, Foco actual, Gente, Herramientas que uso, Términos clave, Mapa del cerebro, Permisos entre áreas), `Home/About Me.md`, fichas CRM por persona (`type: person`), `Mapa/Dónde vive cada cosa.md` y una decisión con el esquema de decisión y su procedencia (`source_type`, `source_id`, `captured_at`, `confidence`, `last_verified`, `freshness_days`). Siguen las convenciones del AI Brain Starter. En `/primer-dia` se pueden abrir y leer. No ejecutamos el starter real contra ellos en este prototipo.
- **Permisos por área, con registro.** Cada regla tiene dueño del dato y nivel. Amanita revisa y deja registro de lo que lee cada honguito. Lo que no está aprobado se escribe en los archivos como "pendiente del sí de" y no se usa. Lo marcado "Nunca" no se comparte ni se muestra.
- **"Nada sale sin tu sí".** Solo se producen borradores: "Dejar en borradores de Gmail" o "Dejar listo en WhatsApp", con "Corregir" y "Descartar". Cada borrador cita sus fuentes y, si toca dinero de otra área, espera el sí de su dueño en su Bandeja. Mycelium hoy deja borradores y la persona envía.

### Qué falta para producción

Dicho con honestidad, esto es un prototipo navegable con datos sintéticos. Falta:

1. **Conectores reales** a Gmail, Drive, WhatsApp y Slack, con OAuth y permisos mínimos. Hoy el corpus es un archivo de datos de ejemplo.
2. **Un modelo de lenguaje detrás del motor**, para entender preguntas libres y redactar borradores con el tono de la persona. Debe conservar las reglas de hoy: citar fuente y decir "no sé" cuando no hay.
3. **Persistencia.** Hoy el estado de la sesión (respuestas, permisos aprobados, borradores) vive en memoria y se pierde al recargar. Solo el fondo elegido se guarda en el navegador. Hace falta guardar los archivos del cerebro y las reglas de permisos de cada persona.
4. **Envío y aprobación reales.** Los botones de borrador y "Mandar a la Bandeja" son simulados.

## Cómo correrlo

Requisitos: Rust (edición 2024) y trunk.

```
rustup target add wasm32-unknown-unknown
cargo install trunk
cargo test --workspace
cd crates/web && trunk serve
```

Pruebas: `cargo test --workspace` corre **481 pruebas** (157 en `memoria`, 324 en `web`) y pasan todas. Cubren la lógica de datos, permisos, archivos del cerebro, tema (contraste sobre decenas de fondos) y las funciones puras de las páginas.

Despliegue, desde la carpeta `app/`:

```
cd crates/web && trunk build --release && cd ../..
npx wrangler deploy
```

## Datos

Todo es ficticio. La empresa es Andina Alimentos, una distribuidora de café de origen y harinas con 28 personas. Los clientes, las cifras, los correos y las llamadas son datos sintéticos hechos para el demo. Al pie de cada pantalla dice: "Datos de ejemplo de una empresa ficticia."

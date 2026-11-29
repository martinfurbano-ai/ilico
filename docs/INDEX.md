# INDEX: memoria del proyecto (léela primero, siempre)

Proyecto: entrada al Hackathon 30X, reto Mycelium "Comienza con tu segundo cerebro" (no code; nosotros entregamos un prototipo navegable hecho en Rust).
Nombre del proyecto (solo README, repo, Worker y pitch): Ilico. En la interfaz la marca es Mycelium: el prototipo es el onboarding de Mycelium. Entrega: domingo 29 nov 2026, 12:00 hora Panamá, en HackRadar: prototipo publicado + pitch de 3 min.
Brief oficial: ../fuentes/brief-hackradar.md. Notas del kickoff: ../NOTAS-kickoff.md. Material de Mycelium: ../fuentes/ (PDFs, repo ai-brain-starter, web).

## Reglas para todos los agentes
1. Tocas SOLO los archivos de tu tarea (ver tabla). Si necesitas cambiar un contrato compartido, no lo cambies: escríbelo en tu archivo de estado como "pedido al coordinador".
2. Rust y nada más. Front: Leptos CSR con trunk. Sin JavaScript propio salvo lo que Leptos genere.
3. Datos 100 % ficticios (empresa Andina Alimentos). Prohibido copiar código, textos o datos de otros proyectos.
4. Textos de la interfaz en español neutro latino, frases cortas, sin rayas largas (el carácter de raya larga está prohibido en todo: código, comentarios, textos). Usa comas, dos puntos o paréntesis.
5. Diseño: vidrio líquido agéntico sobre CUALQUIER fondo (el usuario elige o sube uno). Usa solo las clases y variables de crates/web/style/main.css (las define el coordinador). PROHIBIDO escribir colores fijos (hex, rgb, nombres) en Rust o en style=: todo color sale de una variable (--tinta, --tinta-2, --tinta-3, --acento, --cifra, --bien, --atencion, --riesgo, --serie-1..4, --relleno, --linea), porque memoria::tema las recalcula para que siempre se lean sobre el fondo elegido. Toda superficie es vidrio (.tarjeta, .vidrio, .panel). Si te falta una clase, pídela en tu estado y usa la más cercana.
6. Compila con tu propio directorio de build para no bloquear a otros: CARGO_TARGET_DIR=target/agentes/<tu-id>. Antes de terminar: cargo fmt en tus archivos, cargo clippy (con -D warnings) y cargo test del crate que tocaste (para web: cargo check --target wasm32-unknown-unknown -p web). Lee la salida; no digas que pasa si no la viste pasar.
7. Escribe la prueba que falla primero para la lógica nueva (memoria tiene tests nativos).
8. Devuelve objetos nuevos en vez de mutar entradas (preferencia fuerte de Martín).
9. Nada de git commit, push ni deploy: el coordinador integra y publica.
10. Al terminar escribe docs/status/<tu-id>.md (hecho, archivos, pruebas con su resultado, pendientes, pedidos) y responde al coordinador en 10 líneas o menos.

## Concepto (resumen; detalle en docs/CONCEPTO.md v2, que manda sobre este resumen; material real en ../fuentes/RESUMEN.md)
Área elegida: Ventas. Empresa: Andina Alimentos (la misma empresa ficticia del material de Mycelium: distribuidora de café de origen y harinas, 28 personas). Persona: Sofía Mejía, jefa de ventas. Laura (fundadora) la invitó a montar el cerebro de ventas. Celia es la jefa de gabinete (IA) de Mycelium; Truffle es el agente de ventas, Reishi el de finanzas.
Recorrido: bienvenida, entrevista inicial, mapa de dónde vive la información, permisos entre áreas, primer día con hallazgos, y 3 casos de uso diarios (clientes que se enfrían, preparar una visita, decidir un descuento) más "Pregúntale".

## Arquitectura
- crates/memoria: lógica pura y datos (sin Leptos). Tests nativos.
  - model.rs: tipos compartidos (contrato, ver docs/CONTRATOS.md).
  - fecha.rs: fechas simples.
  - corpus.rs: datos ficticios de Andina.
  - motor.rs: respuestas a preguntas, hallazgos, casos de uso, mapa.
  - permisos.rs: reglas de qué comparte cada área.
- crates/web: app Leptos CSR (trunk). src/main.rs (router), src/components.rs, src/pages/*.rs (una página por archivo). style/main.css (del coordinador).
- Publicación: Worker de Cloudflare con assets estáticos (wrangler.jsonc apunta a crates/web/dist). Sin backend.

## Tareas y dueños
| id | tarea | archivos (solo estos) |
|---|---|---|
| S0 | andamio del workspace, contratos en código, stubs que compilan, router, notas de Leptos | todo el árbol inicial |
| A12 | corpus de Andina y motor (respuestas, hallazgos, casos, mapa, bandeja), en ese orden | crates/memoria/src/corpus.rs, crates/memoria/src/motor.rs |
| A4 | archivos markdown del onboarding (formato AI Brain Starter) | crates/memoria/src/cerebro.rs |
| A3 | permisos entre áreas | crates/memoria/src/permisos.rs |
| W1 | componentes compartidos | crates/web/src/components.rs |
| W2 | bienvenida y entrevista | crates/web/src/pages/bienvenida.rs, entrevista.rs |
| W3 | mapa vivo | crates/web/src/pages/mapa.rs |
| W4 | permisos y primer día | crates/web/src/pages/permisos.rs, primer_dia.rs |
| W5 | casos de uso | crates/web/src/pages/enfriandose.rs, visita.rs, descuento.rs |
| W6 | Pregúntale e Inicio (Home con Bandeja) | crates/web/src/pages/preguntale.rs, inicio.rs |
| R1 | investigación del material de Mycelium | ../fuentes/RESUMEN.md |
| T1 | tema adaptativo al fondo (contraste garantizado) | crates/memoria/src/tema.rs |
| W7 | fondo elegible, subir imagen, aplicar tema | crates/web/src/fondo.rs |
Modelos: A12, A3, A4, T1 y R1 en Sonnet (lógica y datos). W1 a W7 en Opus 5.5 (todo lo que se ve). El diseño visual lo decide el coordinador (Opus 5.5).
Coordinador (sesión principal): este índice, CONCEPTO, CONTRATOS, style/main.css, integración, diseño visual, revisión, deploy.

## Estado
Ver docs/status/. El coordinador resume aquí.

- 29 nov 2026: la compuerta revision-ux pasó en la ronda 13 (UX, UI y código en la misma ronda, objectivePass true) sobre la versión adf08eec del Worker, commit 21f8092. 482 pruebas en verde (157 memoria, 325 web), clippy -D warnings limpio nativo y wasm.
- Mejoras abiertas, de gravedad media, que no bloquean: botón "Ir a Permisos" en la tarjeta de Café Altura de /primer-dia (RUTA_PERMISOS ya existe en primer_dia.rs); estado vacío del mapa en escritorio en la pregunta 1 de la entrevista; nombres de cliente cortados con elipsis en el mapa a 1024 y 320 px.

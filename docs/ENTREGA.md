# Entrega en HackRadar (borrador para copiar)

Nombre del proyecto: Ilico

Reto: Comienza con tu segundo cerebro (Mycelium)

Repositorio: https://github.com/martinfurbano-ai/ilico
Pitch: https://ilico-pitch.martinfurbano.workers.dev
Demo: https://ilico-segundo-cerebro.martinfurbano.workers.dev

Descripción (copiar desde aquí):

Ilico es el onboarding de Mycelium: lleva a una persona nueva desde su primera entrada hasta resolver algo concreto del trabajo en minutos, con su segundo cerebro ya armado.

El problema. Cuando alguien entra a una empresa, todo lo que necesita saber ya existe: miles de correos, archivos, chats y reuniones. Pero nadie se lo cuenta, y su primer mes se va en preguntar dónde está cada cosa y quién decide qué. Mycelium ya conecta esas fuentes. Lo que falta es el primer día: que la persona entienda su cerebro, confíe en él y lo use para algo real.

El recorrido. Seguimos a Sofía, jefa de ventas nueva de Andina Alimentos (empresa ficticia con datos de ejemplo):
1. Bienvenida: Celia, la jefa de gabinete, la saluda por su nombre y le dice qué va a pasar en 4 minutos. Sofía elige su fondo, incluso una foto propia, y la interfaz de vidrio recalcula sus colores para que todo se lea siempre.
2. Entrevista: cinco preguntas con opciones rápidas (qué decide, con quién trabaja, qué herramientas usa, qué le quita tiempo y qué no debe ver nadie fuera de ventas). Mientras responde, su mapa crece en vivo.
3. Mapa vivo: dónde vive cada dato (precios en Drive, cartera en Finanzas, entregas en Slack, decisiones en las actas) y qué fuente falta conectar.
4. Permisos: la frontera entre áreas queda explícita. Finanzas comparte la cartera con Ventas, nunca la nómina. El dueño del dato dice sí desde su Bandeja y Amanita deja registro de todo lo que lee cada honguito.
5. Primer día: tres hallazgos que su equipo ya sabía y ella no, cada uno con su fuente exacta (por ejemplo, el minuto 14 de la llamada con Hotel Casa Verde). Y la lista de archivos que se guardaron en su cerebro, en markdown que cualquier IA puede leer.
6. Home: la Bandeja "Esto espera tu sí" con los borradores que dejaron los honguitos.

Lo que resuelve cada día:
- Clientes que se enfrían: quién no ha respondido en dos semanas, por qué importa y un borrador para cada uno en el tono de Sofía.
- Preparar una visita: quién decide, qué compran, lo conversado, lo prometido, el plazo y el riesgo, en una sola pantalla.
- La pregunta difícil: ¿le doy 8 % a un cliente que debe 18,4 millones? El cerebro cruza cartera (solo lo que Finanzas comparte), lista de precios y la decisión del comité, recomienda 5 % si paga la factura vencida y manda la aprobación a la Bandeja de finanzas.
- Pregúntale: respuestas con "De dónde salió". Si algo no está en el cerebro, lo dice y se lo pasa a Morel. Nunca inventa.

Por qué es viable. Usa el vocabulario y las piezas que Mycelium ya tiene (honguitos, Bandeja, "Nada sale sin tu sí", borradores que tú envías). Lo que deja el onboarding son archivos markdown con el formato que ya lee un segundo cerebro tipo AI Brain Starter, así que se integra sin rehacer nada. Los permisos por área y el registro de Amanita responden la primera pregunta de cualquier empresa antes de conectar sus datos: quién ve qué.

Cómo está hecho. Todo en Rust: una librería de lógica pura (corpus, motor de casos, permisos, cerebro y tema) con 157 pruebas, y una interfaz en Leptos compilada a WebAssembly, publicada como sitio estático en Cloudflare. El tema adaptativo calcula el contraste WCAG contra el fondo elegido o la imagen subida, elige un color de acento lejos del tono del fondo para que resalte y transforma un fondo en otro con una malla animada. Funciona igual en teléfono y computadora.

Qué falta para producción: conectores reales a Gmail, Drive, WhatsApp y Slack, un modelo de lenguaje detrás del motor y persistencia por empresa. El prototipo usa datos sintéticos y lo dice en cada pantalla.

# Spike F1-5: términos de proveedores de letras y firma de código

> Estado: **completado con un hueco** (2026-12-12). No se pudieron leer las páginas oficiales de Musixmatch. Afecta a D-13 (letras) y a la firma de F10 (TRD §9). Rama: `feat/f1-5-legal`.
> Esto no es asesoramiento legal: es lo que dicen las fuentes públicas y la postura técnica que se deriva de ellas.

## 1. LRCLIB
Fuentes leídas:
- https://lrclib.net/
- https://lrclib.net/docs.md (documentación de la API)
- https://github.com/tranxuanthang/lrclib (código del servidor)

| Aspecto | Lo que dice la fuente |
|---|---|
| Qué es | Base de datos de letras gratuita y abierta, con contenido aportado por la comunidad. |
| Licencia de las letras | **No publica términos de uso ni licencia de los datos.** Solo ofrece `POST /api/flag` para que los usuarios denuncien letras por infracción de copyright. |
| Licencia del código del servidor | MIT. Cubre el código, **no las letras**. |
| Clave de API | No hace falta; el acceso anónimo sigue disponible. Existe un registro opcional de aplicaciones con más cuota: las apps cliente usan el encabezado público `Lrclib-App-Id`, que se puede distribuir, y las de servidor una clave secreta. |
| Identificación | **Obligatoria**: User-Agent con nombre, versión y web o correo de la app. Si no se puede fijar, valen `X-User-Agent` o `Lrclib-Client`. |
| Límites (orientativos) | Sin identificar: ~45 peticiones/min por IP. Identificado: ~90/min. App registrada: ~180/min por IP. Respetar `Retry-After` en el error 429 y espaciar las peticiones en lote 200–500 ms. |
| Atribución, caché, volcados | Nada publicado. |

Lectura: el **servicio** se puede usar técnicamente sin clave, pero los derechos de las letras siguen siendo de sus titulares (editoriales y autores). LRCLIB no concede ninguna licencia sobre ellas. Varias fuentes secundarias coinciden: mostrar letras de forma comercial requiere licencia de los titulares; el uso personal o en reproductores de código abierto es el contexto habitual, pero no está "autorizado" por nadie.

## 2. Musixmatch
- **Las páginas oficiales no se pudieron leer**: developer.musixmatch.com, la página de planes y about.musixmatch.com/apis rechazan la descarga automática. El navegador integrado necesita que se pida expresamente usar ese sitio. Los términos oficiales están en musixmatch.com/apiterms, según su propio OpenAPI ([musixmatch-sdk](https://github.com/musixmatch/musixmatch-sdk)).
- **Fuentes secundarias, sin verificar y con precios contradictorios**:
  - El plan gratuito devuelve ~30 % de cada letra, con unas 2000 llamadas al día, y es para desarrollo o uso no comercial.
  - Las letras completas y sincronizadas requieren planes de pago o licencia.
  - Exige mostrar el aviso de copyright y un script de seguimiento junto a la letra.
  - Restringe la caché de letras.
  - Recomienda guardar la clave en un servidor, no en el cliente.
- **Lectura técnica**: aunque esos términos se confirmaran, Musixmatch **no encaja en V1.x**:
  1. Una app de escritorio de código abierto no puede proteger una clave de API sin un servidor propio, y el proyecto no tiene ni tendrá servidor (sin telemetría, D-11).
  2. El 30 % de la letra no cumple el requisito de letras completas o sincronizadas.
  3. Un script de seguimiento choca con "sin telemetría".
  4. Los planes de pago no son viables para un proyecto gratuito.
- **Pendiente (requiere al usuario)**: leer musixmatch.com/apiterms y la página de planes para confirmar o descartar lo anterior. Mientras tanto, la decisión no depende de ello (ver D-13).

## 3. SignPath Foundation (firma Authenticode gratuita para código abierto)
Fuentes leídas:
- https://signpath.org/terms.html (la página está marcada como "Draft")
- https://signpath.org/
- https://signpath.org/apply (el formulario no se mostró)

**Requisitos del proyecto**:
- Licencia aprobada por la OSI **en todos los componentes**, sin doble licencia comercial.
- **Ningún componente propietario.** Las bibliotecas del sistema sí están permitidas.
- Mantenido activamente.
- **Ya publicado en la forma que se quiere firmar.**
- Funcionalidad descrita en la página de descarga.
- Sin malware ni herramientas de hacking.

**Requisitos del proceso**:
- Solo se firman artefactos del propio proyecto, **compilados desde el código del repositorio de forma verificable**. Los scripts de compilación y la configuración de CI cuentan como código.
- **Cada versión requiere aprobación manual** de un miembro del equipo, con roles de autor, revisor y aprobador.
- **MFA obligatorio** para todos los miembros, tanto en SignPath como en GitHub.
- El nombre del producto debe coincidir con el del proyecto y la versión debe ser coherente entre compilaciones.
- Los instaladores deben ofrecer desinstalación.

**Página de "Code signing policy"** en la web del proyecto, con:
- el texto "Free code signing provided by SignPath.io, certificate by SignPath Foundation";
- los roles del equipo;
- una declaración de privacidad.

**Certificado**:
- **Se emite a nombre de "SignPath Foundation"**, no del proyecto. Windows mostrará ese editor.
- La clave privada se guarda en un HSM.

**Admisión**:
- Gratis para proyectos de código abierto.
- Verificación inicial de reputación y control; para ejecutables exigen "una reputación verificable", sin cifra publicada.
- No están obligados a aceptar el proyecto.

**Sin mención de Tauri, Rust ni NSIS.** Solo citan "instaladores MSI" como ejemplo y la integración de CI de forma genérica. Hay que confirmarlo al solicitar.

Consecuencias para el proyecto:
1. **La primera versión pública saldrá sin firmar** porque se exige estar "ya publicado" y tener reputación. SmartScreen avisará, así que el README debe explicar cómo verificar el SHA-256 y la firma minisign del updater. La solicitud se hará después.
2. **Todas las dependencias deben tener licencia OSI**. Hay que añadir `cargo-deny` y una revisión de licencias npm al CI (F2) para que no entre nada propietario.
   - El runtime WebView2 es un componente del sistema, permitido como biblioteca del sistema. Confirmarlo en la solicitud.
   - Nada de SDK o modelos propietarios: afecta a la elección del motor de voz (D-14).
3. **CI con compilación reproducible** desde GitHub Actions, aprobación manual de cada versión, MFA en GitHub (acción del usuario) y página de política de firma: tareas de F10/F11.

## Decisiones derivadas
- **D-13 (letras) → Provisional**:
  - **LRCLIB como único proveedor de V1.x**, función **desactivada por defecto**.
  - Al activarla se muestra este aviso: "las letras provienen de una base comunitaria; los derechos pertenecen a sus titulares".
  - Se consultan **bajo demanda** con User-Agent identificado y **sin caché persistente por defecto** (solo en memoria durante la canción).
  - Botón "denunciar letra" que usa `api/flag`.
  - Proveedor intercambiable detrás de `ILyricsProvider`.
  - Musixmatch descartado para V1.x por las razones técnicas anteriores (X-07).
  - **Revisar antes de publicar V1.x.**
- **D-24 (firma) → Provisional**: primera versión sin firma Authenticode, con checksums y firma minisign; solicitar SignPath Foundation tras la primera versión pública; política de licencias OSI en CI desde F2.

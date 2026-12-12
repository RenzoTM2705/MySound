# SKILLS.md

> Procedimientos repetibles. Ejecuta solo los pasos aplicables y registra cualquier paso omitido con su motivo.

> Si una tarea requiere una capacidad que este set no cubre, **usa la skill `find-skills`** para detectar skills adecuadas; verifica la fuente y el número de instalaciones antes de elegir. Instala **solo la necesaria**, en el proyecto (`.opencode/skills/<id>/` en OpenCode) o global solo si aplica a todos los proyectos, y registra el motivo. **No acumules skills por si acaso**: evita duplicar lo que ya cubre esta plantilla, mantén pocas activas y retira las que dejen de usarse. Toda instalación requiere aprobación previa según `AGENTS.md`.

## 1. Implementar una página o sección
1. Revisar brief, rutas, diseño existente y componentes reutilizables.
2. Confirmar contenido, CTA principal, estados y comportamiento responsive.
3. Definir la jerarquía (H1, secciones por intención y CTA) antes de escribir estilos. Si es una ficha de producto, consultar `docs/UX.md` y sus reglas específicas.
4. Implementar estructura semántica y estilos usando tokens existentes.
5. Añadir estados de carga, vacío, error y éxito cuando aplique.
6. Añadir metadatos de página y enlaces internos pertinentes.
7. Verificar teclado, foco, contraste, alt text y tamaños móviles.
8. Ejecutar lint, typecheck, tests y build disponibles; revisar diff.

## 2. Implementar un formulario
1. Definir campos mínimos, propósito, destinatario y mensaje de éxito.
2. Validar en cliente para UX y en servidor para seguridad.
3. Etiquetar cada campo; asociar errores con `aria-describedby` y `aria-invalid`.
4. Mostrar loading y bloquear envíos duplicados.
5. Manejar errores de red, validación y servidor sin perder datos.
6. Añadir protección anti-spam proporcional (honeypot/rate limit/CAPTCHA si procede).
7. Tras éxito, mostrar confirmación o página de gracias y medir conversión solo si analítica está aprobada.
8. Probar campos vacíos, inválidos, envío exitoso, fallo y teclado.

## 3. Revisar una feature / pull request
1. Comparar cambios con requisitos y alcance.
2. Revisar errores, casos límite, accesibilidad y responsive.
3. Verificar que no hay secretos, datos sensibles ni dependencias no aprobadas.
4. Comprobar enlaces, navegación, estados y manejo de errores.
5. Ejecutar checks disponibles y reportar resultados reales.
6. Confirmar documentación y `.env.example` actualizados si corresponde.
7. Entregar hallazgos por severidad: bloqueante, alto, medio, bajo.

## 4. Preparar lanzamiento
1. Confirmar contenido real, datos de contacto y permisos de imágenes.
2. Ejecutar lint, typecheck, tests y build de producción.
3. Verificar 404, rutas, formularios, enlaces, responsive y navegadores objetivo.
4. Revisar HTTPS, dominio canónico, redirecciones, headers y variables de entorno.
5. Revisar SEO técnico, sitemap, robots, canonical, Open Graph y datos estructurados aplicables.
6. Confirmar privacidad/cookies/aviso legal según jurisdicción y servicios usados; pedir revisión humana/legal cuando corresponda.
7. Configurar analítica solo con consentimiento cuando sea requerido y comprobar conversiones.
8. Confirmar monitoreo, backups y plan de rollback según criticidad.
9. No desplegar ni publicar sin autorización explícita.

## 5. Implementar un endpoint o API
1. Definir primero el contrato: método, ruta, request/response, códigos de estado, autenticación y autorización requeridas.
2. Validar entrada en servidor con esquema; autorización explícita por recurso.
3. Devolver errores consistentes sin filtrar internals; logging estructurado sin secretos ni PII innecesaria.
4. Límite de tamaño de payload y rate limiting en endpoints sensibles o costosos.
5. Escribir tests: caso feliz, validación inválida, sin auth, sin permisos y casos límite; mockear servicios externos.
6. Si hay código en navegador, verificar que ninguna clave privilegiada se expone al cliente.
7. Actualizar `CONTEXT.md`, `.env.example` y la documentación de API si cambias contrato o variables.

## 6. Cambiar el esquema / migración
1. Revisar el esquema actual y los datos existentes; confirmar backup antes de cualquier cambio destructivo (requiere aprobación).
2. Escribir una migración pequeña, versionada y reversible; constraints e índices explícitos.
3. Probar en copia/staging con datos representativos; aplicar y revertir si es viable.
4. Actualizar RLS/políticas, tipos generados y seeds según corresponda.
5. Verificar la app antes y después del despliegue de la migración; documentar en `CONTEXT.md`.

## 7. Documentar una decisión
1. Explicar contexto y problema.
2. Registrar opciones consideradas y decisión tomada.
3. Añadir consecuencias y limitaciones.
4. Actualizar `CONTEXT.md` si es arquitectura; `MEMORY.md` si es una restricción/decisión estable.

## 8. Preparar un traspaso entre modelos
1. Detener nuevas tareas de implementación.
2. Inspeccionar el estado real del repositorio (archivos, diff, tests).
3. Actualizar `.agent-state/CURRENT_TASK.md`: objetivo, fase, hecho, pendiente, archivos y próxima acción.
4. Completar `.agent-state/HANDOFF.md`: cambios, decisiones, problemas, pruebas reales, restricciones y contexto mínimo.
5. No declarar pruebas que no se ejecutaron; indicar las que fallaron o quedaron pendientes.
6. Verificar que la documentación coincida con el repositorio; corregir contradicciones antes de transferir.
7. Indicar al siguiente agente qué leer y cuál es el primer paso.

## 9. Ejecutar una auditoría QA
1. Leer requisitos, criterios de aceptación y el `QA_REPORT.md` anterior si existe.
2. Revisar el diff y los archivos afectados; no confiar solo en la descripción del cambio.
3. Ejecutar los checks permitidos y registrar resultados reales; si no se pueden ejecutar, indicar el motivo.
4. Clasificar hallazgos: CRÍTICO, ALTO, MEDIO o BAJO.
5. Determinar estado: APROBADO, APROBADO CON OBSERVACIONES o RECHAZADO.
6. Registrar todo en `.agent-state/QA_REPORT.md`; QA no modifica código.
7. Entregar correcciones a Developer y verificar después que se hayan aplicado.

## 10. Compactar y continuar
1. La compactación de la conversación **no sustituye** la memoria persistente.
2. Antes de compactar, actualizar `CURRENT_TASK.md` y `HANDOFF.md` con lo que no deba perderse.
3. Conservar decisiones, estado de implementación, archivos modificados, errores y tareas pendientes; eliminar explicaciones repetitivas.
4. Después de compactar o cambiar de modelo, leer `HANDOFF.md` y verificar que coincida con el repositorio.
5. No asumir que todos los proveedores compactan igual: usar el mecanismo disponible en OpenCode y en el proveedor correspondiente.

## 11. Skills por dominio (descubrir, no asumir)
Antes de instalar, confirma disponibilidad, compatibilidad con el agente y calidad de la fuente. Las mismas skills pueden usarse con DeepSeek o Claude si el entorno las soporta; no las vincules a un modelo por prejuicio.

| Dominio | Skills candidatas | Uso |
|---|---|---|
| Frontend / UI | Impeccable, Frontend Design | Componentes, estados, responsive, sistema visual |
| Backend / API | API Design, Database Design | Contratos, validación, esquema y consultas |
| Calidad | TDD, Systematic Debugging | Pruebas y diagnóstico metódico |
| Documentación | Documentación / refactor localizado | Actualizar docs y reorganizar sin cambiar alcance |
| Seguridad | Auditoría de seguridad (si existe) | Revisión profunda de superficie de ataque |

- Si no existe una skill adecuada, no la inventes: usa los procedimientos de este archivo o pide aprobación para crear una.
- No dupliques skills globales en el proyecto ni al revés.
- Retira las skills que dejen de aportar y registra el motivo de las que se queden.

# SECURITY_CHECKLIST.md

> **Aplicabilidad en Isla Musical:** aplica Secretos (claves de firma del updater solo en secretos de CI), Entradas/archivos (importación de temas e imágenes), errores y logs, dependencias, CSP de la WebView. **N/A**: SQL/RLS/autorización de servidor, sesiones/cookies, CORS, rate limiting, checkout/pagos/cupones, admin y roles — motivo: no hay servidor ni cuentas. Amenazas específicas en `docs/TRD.md` §7.

## Secretos y configuración
- [ ] `.env*` local está ignorado; `.env.example` contiene solo nombres y placeholders.
- [ ] No hay API keys privadas, tokens, contraseñas ni service-role keys en frontend.
- [ ] Si un secreto fue committeado, se revocó/rotó; borrarlo del último commit no basta.
- [ ] Variables públicas se consideran visibles para cualquier usuario.

## Datos y acceso
- [ ] Validación y autorización se ejecutan en servidor.
- [ ] Queries parametrizadas; no concatenar input en SQL.
- [ ] RLS habilitada y políticas probadas para tablas accesibles desde cliente.
- [ ] Mínimo privilegio: usuarios solo acceden a los registros permitidos.
- [ ] El servidor permite únicamente campos editables explícitamente (evitar mass assignment).
- [ ] Se devuelven solo los datos necesarios.
- [ ] Datos sensibles cifrados en tránsito y, cuando corresponda, en reposo.
- [ ] Contraseñas con algoritmo de hash apropiado (Argon2id/bcrypt gestionado por librería confiable); nunca cifrado reversible ni texto plano.
- [ ] Sesiones/cookies con Secure, HttpOnly y SameSite apropiados.

## Entradas, archivos y abuso
- [ ] Validar tipo, tamaño y contenido de archivos; no confiar en extensión/MIME del cliente.
- [ ] Sanitizar contenido solo cuando se renderice como HTML; preferir evitar HTML arbitrario.
- [ ] Rate limiting en endpoints sensibles y costosos.
- [ ] Protección anti-bot/spam proporcional al riesgo y accesible.
- [ ] Errores no filtran stack traces, secretos ni datos internos.
- [ ] Logs no contienen credenciales, tokens ni datos personales innecesarios.

## Transporte y dependencias
- [ ] HTTPS forzado; headers de seguridad configurados y probados.
- [ ] CSP definida y ajustada a recursos realmente usados; evitar `unsafe-eval` si es posible.
- [ ] Dependencias y lockfile auditados; revisar alertas antes de actualizar.
- [ ] CORS restringido a orígenes necesarios.
- [ ] Backups protegidos y restauración evaluada si se almacenan datos críticos.

## Superficies de abuso frecuentes (si aplica)

Marca N/A con motivo lo que no corresponda al proyecto. Estas reglas complementan —no sustituyen— las secciones anteriores.

- [ ] **Admin y roles:** proteger rutas y acciones privilegiadas en servidor, nunca solo ocultar la UI; en el registro, ignorar cualquier `role`/permiso enviado por el cliente y asignar el rol por defecto en servidor.
- [ ] **IDs:** autorizar por recurso en cada endpoint (propiedad/tenant); conocer un ID no debe dar acceso al registro.
- [ ] **Checkout:** precio y totales calculados en servidor desde el catálogo; nunca aceptar el precio del cliente; cantidades enteras mayores que cero con límite superior, validadas en servidor.
- [ ] **Pagos:** marcar una orden como pagada solo con el evento/webhook verificado del proveedor (y con idempotencia); no fiarse del estado enviado por el navegador.
- [ ] **Cupones:** límite de usos, expiración y ámbito por usuario; validar siempre en servidor para impedir descuentos infinitos.
- [ ] **Si la app usa LLM:** separar instrucciones del sistema de los datos no confiables del usuario; tratar la salida como datos, no como órdenes; no ejecutar herramientas ni acciones con la salida sin validación (inyección de prompt).

## Reglas
- No prometas seguridad absoluta ni cumplimiento legal automático.
- No implementes controles que requieren backend solo en frontend.
- Escala a revisión humana los datos sensibles, pagos, autenticación, permisos y requisitos regulatorios.
- Escala también a revisión humana/aprobación el tratamiento de datos de menores, el envío de emails a usuarios y cualquier cambio en precios, reembolsos o políticas comerciales; no redactes esas políticas automáticamente.

# Política de seguridad

## Versiones con soporte

Solo la última versión publicada recibe correcciones de seguridad.

## Cómo informar de una vulnerabilidad

No abras un issue público. Usa el [aviso privado de GitHub](https://github.com/RenzoTM2705/MySound/security/advisories/new) e incluye:

- la versión de MySound y de Windows;
- cómo reproducirlo;
- qué impacto tiene.

Recibirás respuesta en cuanto sea posible. Cuando haya corrección, se publicará con el aviso y el reconocimiento a quien lo informó, si lo desea.

## Qué cubre

- El ejecutable, el instalador y la versión portable.
- El sistema de actualizaciones: firma de paquetes y `latest.json`.
- La importación de temas (`.mysoundtheme`) y de configuración.
- Los comandos entre la interfaz y el núcleo.

## Cómo verificar lo que descargas

- Compara el hash SHA-256 con `SHA256SUMS.txt` de la misma versión.
- Las actualizaciones automáticas se instalan solo si su firma coincide con la clave pública incluida en la app.

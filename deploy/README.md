# Uptime

Despliegue del fork de Uppybase con Keycloak nativo, Nginx y Certbot DNS de DigitalOcean, operado por el usuario `crossmedia` con Podman Compose.

- URL: **https://uptime.cross-media.es:8501**
- Proyecto Compose: `crossmedia-ssl-monitoring`, independiente del Monitoring anterior.
- Realm: `https://auth.cross-media.es/realms/crossmedia`.
- Cliente nuevo: `ssl-monitoring`. No modificar el cliente `monitoring` de otra aplicación.
- Puerto publicado: únicamente TCP **8501**, por Nginx. PostgreSQL, Redis y Uppybase no publican puertos.
- La imagen propia se construye en el servidor desde este código; no hace falta publicar una imagen en un registro.
- No se utiliza Python del host. El compilador, los clientes PostgreSQL y Certbot viven en contenedores. El pequeño servicio de systemd de usuario solo arranca y para Compose; no usa Quadlet.

## Ubicación del código y los datos

| Contenido | Ruta en el servidor |
| --- | --- |
| Código recuperable desde Git | `/opt/infrastructure/crossmedia/uptime` |
| Configuración privada y claves | `/storage/crossmedia/uptime/.env` |
| PostgreSQL y Redis | `/storage/crossmedia/uptime/postgres`, `redis` |
| Archivos de aplicación y copias programadas | `/storage/crossmedia/uptime/app-storage` |
| Certificados y cuenta ACME | `/storage/crossmedia/uptime/letsencrypt` |
| Trabajo, registros y recarga de Certbot | `/storage/crossmedia/uptime/certbot` |
| Token DigitalOcean | `/storage/crossmedia/uptime/secrets/digitalocean.ini` |
| Copias manuales y archivos de migraciones | `/storage/crossmedia/uptime/backups`, `migrations` |
| Registros privados y de contenedores | `/storage/crossmedia/uptime/logs` |

Los scripts leen siempre el `.env` externo. Para operaciones Compose manuales usar `./scripts/compose.sh` desde `deploy/`: añade las rutas de configuración correctas y funciona también durante la transición. No ejecutar `configure.sh` para migrar una instalación existente. Las imágenes y la caché de Podman se pueden reconstruir; sus directorios internos no se trasladan. Los registros nuevos de contenedores usan archivos en `logs/containers/`, con límite de 10 MB por contenedor.

La ruta de datos predeterminada es `/storage/crossmedia/uptime`. `UPTIME_STATE_DIR` permite cambiarla antes de ejecutar los scripts; debe ser absoluta y estar fuera del código. No cambiarla entre operaciones de una misma instalación. Si se usa otra ruta, mantenerla también en el servicio de arranque.

## Migrar la instalación existente y renombrar el código

Esta operación conserva URL, puerto **8501**, cliente Keycloak **ssl-monitoring**, grupos, claves, monitores, canales y política de copias. Se mantiene el identificador Compose **crossmedia-ssl-monitoring** para reconocer los contenedores existentes. `compose.legacy.yaml` sirve exclusivamente para la transición y la recuperación de los volúmenes anteriores.

### Primera fase: comprobar, sin detener servicios

Como `crossmedia`, desde el directorio actual:

```bash
cd /opt/infrastructure/crossmedia/ssl-monitoring
git pull --ff-only origin feat/keycloak-oidc
./deploy/scripts/migrate-storage.sh --check
```

Revisar las siete rutas de origen, los tamaños y el espacio disponible. El destino debe estar vacío y no tener una configuración previa. No se crea ni se copia nada en esta fase. Si hubo un intento anterior fallido, revisar sus archivos antes de reintentar; el script se niega a mezclar datos parciales.

### Segunda fase: trasladar los datos

Prever una interrupción durante la copia y la comprobación. Pausar temporalmente el monitor que vigila al propio servicio para evitar avisos de esa interrupción. Como `crossmedia`, con el código todavía en su ubicación anterior:

```bash
./deploy/scripts/migrate-storage.sh --apply
./deploy/scripts/enable-startup.sh
./deploy/scripts/status.sh
```

El script detiene primero web, worker, scheduler, Nginx y renovación. Guarda un dump de PostgreSQL, su catálogo, los conteos de monitores/canales/usuarios y una copia de la configuración. Después detiene PostgreSQL y Redis, copia los siete volúmenes conservando permisos y propietarios mediante `podman unshare`, y compara todos los archivos antes de arrancar desde las rutas nuevas. También guarda los registros anteriores de contenedores.

Comprueba PostgreSQL, Redis, HTTPS, los mismos conteos y que el `.env` no cambió. Tras el éxito, traslada el `.env` y `state/` antiguos al archivo privado `migrations/<fecha>/legacy-code/`, fuera del código. Los volúmenes originales siguen intactos para recuperación. Ante un fallo intenta reactivar los servicios desde esos volúmenes y conserva los archivos de origen. Un marcador de fallo hace que los scripts continúen seleccionando la instalación antigua. Revisar el resultado y el registro privado antes de cualquier nuevo intento.

Abrir **https://uptime.cross-media.es:8501**, comprobar la entrada por Keycloak, monitores e historial, canal Slack y configuración de copias. Reanudar el monitor del propio servicio al finalizar. No borrar los volúmenes originales hasta completar las comprobaciones y acordar su retirada.

### Tercera fase: renombrar la carpeta del código

Una vez comprobado el traslado, detener los servicios como `crossmedia`:

```bash
/opt/infrastructure/crossmedia/ssl-monitoring/deploy/scripts/compose.sh stop
```

Desde la cuenta con permisos administrativos, sin sobrescribir un destino existente:

```bash
sudo test ! -e /opt/infrastructure/crossmedia/uptime && sudo mv -T /opt/infrastructure/crossmedia/ssl-monitoring /opt/infrastructure/crossmedia/uptime
```

Después volver a una sesión de `crossmedia` y ejecutar:

```bash
cd /opt/infrastructure/crossmedia/uptime/deploy
./scripts/enable-startup.sh
./scripts/start.sh
./scripts/status.sh
systemctl --user is-enabled crossmedia-ssl-monitoring.service
```

Esto actualiza el servicio de usuario y recrea Nginx para que sus montajes de archivos de Git utilicen la carpeta nueva. El resto de datos ya se encuentra en `/storage/crossmedia/uptime`. Comprobar de nuevo el acceso en el navegador. La copia de recuperación local no protege frente a perder el servidor; el destino externo sigue pendiente.

## Cambio de dominio de una instalación existente

La URL activa se toma del `APP_URL` del `.env` existente. Actualizar el código no cambia ese valor ni regenera secretos. El puerto continúa siendo **8501**, y se mantienen las rutas de datos, el proyecto Compose y el cliente Keycloak `ssl-monitoring`.

1. Crear el DNS de `uptime.cross-media.es` hacia la misma dirección del servicio actual.
2. Entrar en la raíz del repositorio y actualizar esta rama:

```bash
cd /opt/infrastructure/crossmedia/uptime
git pull --ff-only origin feat/keycloak-oidc
```

3. Emitir el certificado nuevo mientras sigue activa la URL anterior:

```bash
./deploy/scripts/certificate.sh issue --domain uptime.cross-media.es
```

El script reutiliza el token DigitalOcean guardado y pide el email de contacto. No modifica `APP_URL`. Conserva también el certificado anterior para permitir una vuelta atrás.

4. En Keycloak, realm `crossmedia`, **editar el cliente existente `ssl-monitoring`**, sin reimportarlo ni cambiar el secreto. Añadir estas direcciones conservando temporalmente las antiguas:

| Campo | Dirección nueva |
| --- | --- |
| Valid redirect URIs | `https://uptime.cross-media.es:8501/auth/keycloak/callback` |
| Valid post logout redirect URIs | `https://uptime.cross-media.es:8501/login` |
| Web origins | `https://uptime.cross-media.es:8501` |

Poner Root URL y Home URL en `https://uptime.cross-media.es:8501` y guardar.

5. Pausar temporalmente solo el monitor TLS que vigila al propio servicio, para evitar alertas del cambio de nombre.
6. Ejecutar el cambio, sin construir ni migrar la base de datos:

```bash
./deploy/scripts/switch-domain.sh uptime.cross-media.es
```

El script comprueba primero el certificado y la configuración Nginx en un contenedor temporal. Guarda el `.env` anterior en `/storage/crossmedia/uptime/domain-changes/` con permisos privados, actualiza solamente `APP_URL` y recrea app, worker, scheduler y Nginx con la imagen existente. Comprueba HTTPS local con el nombre nuevo. Ante un fallo posterior al cambio intenta restaurar el `.env` anterior y recrear esos procesos con la URL anterior; informa si esa recuperación necesita revisión.

7. Abrir **https://uptime.cross-media.es:8501** y comprobar el acceso local, el acceso Keycloak y el cierre de sesión desde una ventana privada.
8. Cambiar a `uptime.cross-media.es`, puerto `8501`, el host del monitor TLS del propio sistema y reanudarlo. Comprobar que queda Up; los monitores de otros destinos y el canal Slack conservan su configuración.
9. Tras confirmar el funcionamiento, retirar del cliente Keycloak las direcciones antiguas. No borrar certificados ni copias de recuperación durante la transición.

El script no comprueba el DNS público ni la configuración del cliente Keycloak: ambas comprobaciones se completan con el operador antes de cambiar la URL.

## 1. Preparar el directorio y comprobar

Ejecutar en el servidor como `crossmedia`, sin `sudo`. La ruta de este proyecto es distinta a la del Monitoring existente. No reutilizar sus volúmenes o `.env`.

```bash
mkdir -p /opt/infrastructure/crossmedia/uptime
```

```bash
ls -la /opt/infrastructure/crossmedia/uptime
```

Si la carpeta contiene archivos, detenerse aquí y revisar su contenido antes de clonar. No vaciarla ni copiar encima. Si ya hay una copia Git, comprobar su repositorio, rama y cambios locales antes de actualizarla. El comando siguiente solo corresponde a una carpeta vacía o que todavía no existe.

Ejecutar cada comando por separado y detenerse si falla.

```bash
git clone --branch feat/keycloak-oidc https://github.com/dvillar-crossmedia/uppybase.git /opt/infrastructure/crossmedia/uptime
```

```bash
cd /opt/infrastructure/crossmedia/uptime/deploy
```

```bash
./scripts/configure.sh
```

```bash
./scripts/preflight.sh
```

Revisar el resultado antes de continuar. `configure.sh` genera secretos con permisos privados y se niega a sobrescribir una configuración existente. `preflight.sh` no instala ni inicia servicios. Comprueba Podman, el proveedor Compose, la configuración, espacio y el puerto. El puerto está por encima de 1024 y es compatible con publicación rootless sin cambiar el límite de puertos del host.

La construcción inicial compila Rust y la interfaz: reservar tiempo, memoria y espacio. El Dockerfile limita Rust a dos trabajos paralelos; se pueden usar menos con `./scripts/compose.sh build --build-arg CARGO_BUILD_JOBS=1 app`. No se impone ningún cambio de recursos al resto de servicios del servidor.

Compose no fuerza `net.ipv4.ping_group_range`: el rango amplio del original puede impedir que Podman rootless cree incluso el contenedor de migración. Los monitores ping requieren una validación independiente de los permisos ICMP del entorno antes de usarlos; las migraciones y comprobaciones HTTP/TLS no necesitan ese ajuste.

## 2. DNS, red y certificado

Crear el registro A, y AAAA solo si se va a atender IPv6, de `uptime.cross-media.es` hacia la dirección que alcance el servidor. Permitir TCP 8501 en el cortafuegos y las reglas de red que correspondan. Los scripts no modifican el cortafuegos, DNS, rutas ni otros servicios.

La zona DNS debe estar gestionada de forma autoritativa por DigitalOcean. Abrir la consola de DigitalOcean en el navegador, entrar en API y crear un token para Certbot con permisos de dominio **read, create, delete**. El complemento crea y elimina TXT para el desafío DNS-01. No necesita publicar el puerto 80.

```bash
./scripts/certificate.sh
```

El script pide el token sin mostrarlo y el email de contacto de Let's Encrypt. El token se guarda únicamente en `/storage/crossmedia/uptime/secrets/digitalocean.ini`, con permisos 600. La imagen utilizada es `docker.io/certbot/dns-digitalocean:v5.10.0`.

No ejecutar repetidamente emisiones para depurar fallos: revisar primero el registro privado que indica el script. Si la zona está en otro proveedor, el token no permitirá completar DNS-01.

## 3. Construir y desplegar

```bash
./scripts/deploy.sh
```

Si una corrección afecta solo al despliegue y la imagen ya terminó de construirse correctamente, se puede reanudar sin compilar:

```bash
./scripts/deploy.sh --skip-build
```

Esta opción exige que la imagen configurada exista localmente. Tras cambios de código o de versión, ejecutar el despliegue normal para reconstruirla.

El script construye la imagen propia, comprueba el certificado, detiene solo los procesos de este proyecto y arranca PostgreSQL y Redis. Si encuentra una base existente hace una copia, aunque PostgreSQL estuviera parado antes de iniciar el script, y ejecuta la migración antes de servir tráfico. Si una migración falla, deja esos procesos detenidos para revisar el error; no intenta revertir ni borrar la base.

En la primera instalación pide interactivamente el nombre, correo y contraseña de un administrador local **antes de abrir HTTPS**. Utilizar un correo diferente al de la cuenta Keycloak. La contraseña requiere entre 16 y 72 bytes y no se muestra. Guardarla en el gestor de contraseñas; esa cuenta permite entrar si Keycloak no está disponible. Si se cancela la inicialización, repetir `deploy.sh` cuando se pueda completar.

```bash
./scripts/status.sh
```

Abrir en el navegador **https://uptime.cross-media.es:8501/login** y entrar con la cuenta local. Activar su doble factor desde los ajustes de seguridad. La creación inicial ya está cerrada y `/setup` no permite crear otra cuenta.

Los registros de las operaciones Compose se guardan en `/storage/crossmedia/uptime/logs/`, con acceso privado: el proveedor puede incluir secretos al describir comandos fallidos. No pegar esos archivos completos en chats. Los logs de acceso de Nginx están desactivados para no registrar códigos OIDC en las URLs de retorno.

## 4. Crear grupos y cliente en Keycloak

1. Abrir **https://auth.cross-media.es** en el navegador y entrar en la administración.
2. Seleccionar el realm **crossmedia**.
3. En **Groups**, crear `ssl-monitoring-admins` y `ssl-monitoring-viewers`. Sus rutas completas serán `/ssl-monitoring-admins` y `/ssl-monitoring-viewers`.
4. Asignar la cuenta que administrará Uppybase al grupo de administradores. Para la primera prueba, preparar también un usuario de consulta y uno ajeno a ambos grupos.
5. En **Clients**, importar **keycloak-client.json** desde esta carpeta. Si ya existe un cliente llamado `ssl-monitoring`, revisar ese cliente en vez de sobreescribirlo o importar otro.
6. Confirmar: protocolo OpenID Connect, autenticación de cliente activada, Standard flow activado y PKCE **S256**. Desactivar Implicit flow, Direct access grants y Service accounts. Firma de ID token **RS256**.
7. Revisar estas direcciones exactas, sin comodines:

| Campo | Valor |
| --- | --- |
| Root URL / Home URL | `https://uptime.cross-media.es:8501` |
| Valid redirect URI | `https://uptime.cross-media.es:8501/auth/keycloak/callback` |
| Valid post logout redirect URI | `https://uptime.cross-media.es:8501/login` |
| Web origins | `https://uptime.cross-media.es:8501` |

8. Comprobar que los scopes **profile** y **email** están asignados y que el mapper **monitoring-groups** devuelve `groups` como lista de rutas completas, incluido en **UserInfo**. La plantilla incluye ese mapper.
9. Comprobar que Keycloak devuelve un correo verificado para los usuarios autorizados. La integración rechaza correos no verificados; no se desactiva esta comprobación.
10. En **Credentials**, obtener o generar el secreto de este cliente y guardarlo en el gestor de contraseñas. No enviarlo por chat.

```bash
./scripts/keycloak-enable.sh
```

El script pide las rutas de grupos y el secreto de forma privada. Activa Keycloak en `/storage/crossmedia/uptime/.env` y recrea únicamente los procesos de Uppybase y Nginx.

Mantener abierta la sesión local de emergencia y abrir una ventana privada del navegador. Entrar en la URL de Uppybase y pulsar **Continue with Keycloak**. Comprobar:

- Administrador: accede y puede gestionar monitores.
- Consulta: accede al panel, pero no puede gestionar configuración.
- Usuario fuera de los grupos: acceso rechazado.
- Cerrar sesión: se destruye la sesión local y se pasa al logout de Keycloak. Keycloak puede pedir confirmación de cierre.
- La cuenta local sigue funcionando con su contraseña y doble factor.

La identidad se asocia por **issuer + subject**, nunca solo por correo. Si el correo ya pertenece a otra cuenta, se rechaza el acceso; no se enlaza automáticamente. El nombre, correo y rol federados se actualizan desde Keycloak al entrar. La aplicación no permite cambiarlos localmente.

La sesión federada caduca como máximo a los 15 minutos o cuando caduque el ID token, lo que suceda antes. No se renuevan tokens ni hay logout por backchannel. Una retirada de grupo o desactivación de cuenta se verifica en la siguiente entrada y queda acotada por ese plazo. Las claves de API de Uppybase son credenciales independientes: revocarlas por separado al retirar accesos. Las páginas públicas y las URLs heartbeat conservan su funcionamiento sin un redirect de Keycloak delante.

Si es necesario desactivar la integración:

```bash
./scripts/keycloak-disable.sh
```

Entrar después con la cuenta local. No borrar ni recrear usuarios para recuperar acceso.

## 5. Slack y primeros monitores

1. Abrir el espacio Slack en el navegador, crear o elegir una aplicación y activar **Incoming Webhooks**.
2. Autorizar el canal elegido y guardar su webhook en el gestor de contraseñas.
3. En Uppybase, abrir **Alerting → Channels** (`/notifications`) y crear un canal de tipo **Slack**. Pegar allí el webhook y guardar.
4. Ejecutar **Test** y confirmar que llega al canal correcto. Esta acción envía un mensaje real.
5. Crear los monitores y asociar expresamente el canal. Como primer monitor puede vigilarse el TLS de `uptime.cross-media.es` en el puerto **8501**. Añadir también los destinos HTTP/TLS acordados, sin inventar otros servicios.
6. Probar una caída y recuperación de un objetivo controlado. Confirmar que los reintentos evitan alertas transitorias y que llegan ambos avisos.
7. Revisar reglas y recordatorios en Alerting. Si no se quieren mensajes repetidos, dejar desactivados los recordatorios.

El webhook se guarda cifrado con `APP_KEY`. No se necesitan `SLACK_BOT_TOKEN` ni `SLACK_SIGNING_SECRET` para este canal. La configuración de un único umbral TLS no equivale a una escalada 30/14/7/3/1: diseñar y verificar expresamente las reglas si se quiere esa secuencia.

## 6. Renovación y arranque automático

`certbot-renew` comprueba la renovación cada 12 horas. Al renovar marca un archivo en un volumen compartido; Nginx comprueba su configuración y recarga el certificado sin parar la app. No se monta el socket de Podman dentro de ningún contenedor. El estado del renovador muestra un fallo si Certbot falla.

Probar con la infraestructura de pruebas de Let's Encrypt:

```bash
./scripts/certificate.sh test-renewal
```

Esta prueba usa realmente la API DNS y crea/elimina TXT. No cambia el certificado productivo.

Para persistir tras reiniciar el servidor, un administrador debe habilitar linger para `crossmedia` si todavía no lo está:

```bash
loginctl enable-linger crossmedia
```

Después, como `crossmedia`:

```bash
./scripts/enable-startup.sh
```

```bash
systemctl --user status crossmedia-ssl-monitoring.service
```

El servicio se habilita para el próximo inicio; los contenedores ya arrancados siguen en ejecución. Tras un reinicio, comprobar también la interfaz, el worker, el scheduler y los monitores. La detección de caída del propio servidor necesita una comprobación desde otra máquina.

## 7. Copias, recuperación y actualizaciones

```bash
./scripts/backup.sh
```

Se guarda un dump de PostgreSQL y el `.env` asociado en `/storage/crossmedia/uptime/backups/`, con permisos privados. Es una copia local: conservar ambos **cifrados fuera del servidor**. La política acordada es una copia diaria a las **04:00, Europe/Madrid**, conservando **14 copias**, por ahora solo en local. Configurar y comprobar la programación en **Settings → Backups**; se conserva en PostgreSQL al migrar. Las copias de la aplicación están bajo `app-storage/`; los dumps manuales de este script tienen su propio directorio y no reciben esa retención automáticamente. Wasabi se configurará más adelante. La pérdida de `APP_KEY` impide recuperar los secretos cifrados. No regenerar `APP_KEY` ni cambiar la contraseña de una base ya inicializada.

Para restaurar la instalación, con la misma `APP_KEY` y la versión de código correspondiente al dump:

```bash
./scripts/restore.sh /ruta/copia.dump
```

El script exige el `.env` asociado junto al dump y la confirmación escrita `RESTAURAR`, detiene los procesos de este proyecto y reemplaza la base. Deja los procesos detenidos al terminar. Revisar canales antes de arrancar para evitar alertas duplicadas, especialmente en una recuperación de prueba.

```bash
./scripts/start.sh
```

Antes de actualizar, crear copia y registrar la revisión instalada. Incorporar únicamente una revisión revisada del fork; no usar `reset --hard` ni actualizar a ciegas desde el original. Después ejecutar `deploy.sh`, que aplica migraciones hacia delante. Si una migración cambia el esquema, volver al binario anterior requiere restaurar su copia: no hay migraciones inversas.

**No ejecutar `podman compose down -v`: elimina los volúmenes.** `/storage/crossmedia/uptime/deployed-source` registra el commit desplegado. Los scripts no eliminan copias antiguas ni cambian una política de retención sin configurarla.

## Verificación antes de dar el sistema por operativo

Pruebas locales de código y configuración no sustituyen la comprobación en el servidor. Confirmar allí HTTPS válido, certificado y renovación DNS-01, los tres perfiles de acceso Keycloak, logout, Slack de prueba/caída/recuperación, persistencia tras reinicio y restauración en un proyecto aislado sin alertas reales. No se han ejecutado cambios en el servidor ni en el realm desde el desarrollo de este fork.

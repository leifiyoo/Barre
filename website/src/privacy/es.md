# Privacidad

Barre es un programa de correo que funciona en tu ordenador. No tiene cuentas de usuario, tus correos nunca pasan por un servidor nuestro y no recibimos nada de la aplicación salvo que aceptes las estadísticas anónimas. Esta página explica en detalle qué hacen con los datos la aplicación y este sitio web, quién más interviene y qué puedes decidir tú.

Última modificación: 1 de enero de 2027.

## Tus correos

Barre se conecta directamente a los servidores de tu proveedor de correo. Recibe los correos por IMAP y los envía por SMTP. Estas conexiones siempre van cifradas, y Barre rechaza los servidores sin cifrado. Ningún correo pasa nunca por un servidor nuestro.

Barre guarda una copia en tu ordenador para que puedas leer y buscar rápido. De forma predeterminada, son los correos del último año. Puedes cambiar este periodo en cada cuenta. La base de datos y los archivos adjuntos están cifrados. Quien pueda usar tu ordenador mientras tienes la sesión iniciada también puede abrir Barre, salvo que actives el bloqueo de la aplicación con una frase de contraseña.

Tu proveedor también guarda tus correos. Para eso se aplica su propia política de privacidad. Lo que haces en Barre, por ejemplo archivar, eliminar o marcar como leído, ocurre también en el proveedor.

## Adjuntos, impresión y archivos guardados

Barre muestra por sí mismo las imágenes, los PDF y los archivos de texto, en un proceso separado sin acceso a la red. Si abres un adjunto en otro programa, Barre deja una copia sin cifrar en su propia carpeta. Barre elimina esa copia cuando se bloquea, se cierra o se vuelve a iniciar. Los archivos que guardas tú o que imprimes como PDF no están cifrados y se conservan hasta que los elimines.

## Contraseñas e inicio de sesión

Las contraseñas están en la base de datos cifrada de tu ordenador. La clave para abrirla está en el almacén de contraseñas de tu sistema: en Windows, el Administrador de credenciales; en macOS, el Llavero; y en Linux, GNOME Keyring o KWallet. Barre solo muestra una contraseña a los servidores de correo de la cuenta correspondiente.

Si inicias sesión con Google o Microsoft, lo haces en tu navegador, en su propia página. Barre nunca ve esa contraseña. Recibe los llamados tokens y los usa únicamente para leer, enviar y organizar tus correos. El token permanente está en la base de datos cifrada. Si quitas la cuenta, Barre elimina los tokens y avisa a Google de que ya no son válidos. Con ello también se cierra la sesión de Barre en tus otros ordenadores. Microsoft no ofrece ninguna forma de hacerlo. Puedes quitar Barre en los ajustes de tu cuenta de Microsoft.

Con los datos obtenidos de las API de Google, Barre cumple la [Google API Services User Data Policy](https://developers.google.com/terms/api-services-user-data-policy), incluidas las normas de uso limitado («Limited Use»).

## Cómo se encuentran los servidores

Barre conoce los servidores de muchos proveedores. Si no conoce el dominio de tu dirección, pregunta a ese dominio y a la lista pública de Mozilla en autoconfig.thunderbird.net. Ambos conocen así el dominio y tu dirección IP, pero no tu dirección de correo ni tu contraseña.

## Imágenes en los correos

Al abrir un correo no se carga nada de internet. Muchos correos contienen imágenes que están en un servidor del remitente. Si se cargan, el remitente conoce tu dirección IP y sabe que has abierto el correo. En el caso de un boletín, también sabe el tamaño de tu ventana y la nitidez de tu pantalla. Por eso Barre pregunta antes. Puedes permitir las imágenes de remitentes concretos o permitirlas siempre. Al cargarlas, Barre no envía cookies ni revela de qué página vienes.

Los enlaces solo se abren en tu navegador si haces clic. Antes, Barre quita los añadidos conocidos que sirven para rastrearte. La baja de un boletín también se produce solo si haces clic. El remitente sabe entonces que te has dado de baja.

## Logotipos de empresas

Barre solo muestra logotipos de remitentes que tu proveedor ha verificado. Muchos logotipos vienen incluidos en Barre, y para ellos no se pregunta a nadie. Los demás los obtiene Barre de los sitios web de las propias empresas, más o menos una vez al mes. De forma predeterminada, son solo empresas conocidas y remitentes en los que confías. El sitio web ve tu dirección IP y que pregunta un programa de correo. No sabe qué correos tienes ni cuál es tu dirección.

Si eliges logotipos para todas las empresas, Barre pregunta enseguida a un máximo de 200 empresas de las que tienes correos. En «Privacidad» también puedes desactivar los logotipos por completo.

## IA

La IA está apagada hasta que tú mismo conectas un servicio. También después, Barre solo envía algo cuando haces clic, o para los resúmenes que activas tú:

- Al resumir, se envían al servicio el texto del correo, su asunto y el nombre del remitente. Una pregunta sobre el correo vuelve a enviar lo mismo, junto con tu pregunta y las respuestas anteriores.
- Al escribir con IA, se envían al servicio lo que pides, tu texto y el correo al que respondes.
- Los resúmenes en la lista están apagados hasta que los activas. Entonces Barre envía por sí solo al servicio los correos nuevos sin leer de la bandeja de entrada y sin boletines: el texto, el asunto y el nombre del remitente. Tú eliges cuántos al día, o sin límite. Si eliges «Todo», envía todos los correos de la bandeja de entrada, también los leídos, los antiguos y los boletines. Si activas los resúmenes de los correos abiertos, se envía cada correo que abres.

Los datos van directamente de tu ordenador al servicio que has elegido: Anthropic, OpenAI, OpenRouter o Google. Se aplican su política de privacidad y los ajustes de tu cuenta en ese servicio. Barre indica a OpenAI que no guarde la respuesta. A OpenRouter le indica que solo use empresas que no recopilen lo que reciben. Con Ollama, todo se queda en tu ordenador.

Para una suscripción a Claude, Barre inicia el Claude Code que está instalado en tu ordenador. De Barre recibe solo el texto y no puede usar herramientas. Por su cuenta, comunica a Anthropic algunas cosas sobre tu ordenador, por ejemplo la versión del sistema y el nombre de la carpeta en la que se ejecuta.

Las claves y los inicios de sesión están en la base de datos cifrada. Al desconectar un servicio, Barre los elimina y avisa a ChatGPT de que el inicio de sesión ya no es válido. ChatGPT reconoce a Barre en este ordenador por un número aleatorio. Ese número se conserva hasta que restablezcas Barre.

## Actualizaciones

Barre busca una versión nueva cuando se inicia, cuando cierras la ventana o la vuelves a abrir, cuando termina y cada cuatro horas. Para ello pregunta a GitHub o al servidor de actualizaciones de tu versión. En Windows también puede hacerlo una tarea del instalador mientras Barre está cerrado. En el instalador puedes quitar esa marca. El servidor ve tu dirección IP y que Barre pregunta. Barre no envía ningún número de versión, ningún identificador tuyo ni nada sobre tus correos.

## Estadísticas anónimas

Algunas versiones de Barre preguntan una vez si quieres que te contemos. No se envía nada si no dices que sí, y puedes desactivarlo en Privacidad. Entonces Barre envía como mucho una vez al día su versión, tu sistema, su idioma y si es tu primer aviso de todos, de esta semana o de este mes. No envía ningún identificador, ninguna dirección ni nada de tu correo.

El aviso llega a un pequeño contador nuestro en Cloudflare, en EE. UU. Cloudflare ve tu dirección IP y deduce de ella el país. El contador solo guarda sumas, ni la dirección ni el aviso. [Política de privacidad de Cloudflare](https://www.cloudflare.com/privacypolicy/).

## Notificaciones y ortografía

Una notificación muestra el remitente, el asunto y el comienzo del correo. Tu sistema puede mostrarla en la pantalla de bloqueo. Puedes limitarlo o desactivarlo en los ajustes de notificaciones. Barre retira las notificaciones cuando se bloquea o se cierra.

La ortografía se revisa en tu ordenador: lo hace Windows, macOS o, en Linux, el propio Barre. Una palabra que añades se guarda en el diccionario de tu sistema y, en Linux, en un archivo de Barre. Ninguno de los dos está cifrado.

## Registros y fallos

Barre escribe un registro en tu ordenador. No contiene el contenido de los correos, ni direcciones, ni contraseñas. Barre no envía informes de fallos.

## Este sitio web

Este sitio web no usa cookies, no cuenta visitantes y no carga nada de otras empresas. Las fuentes y las imágenes están en el propio sitio. En la página de inicio, un pequeño script lee el idioma de tu dispositivo y abre la página correspondiente. No guarda ni envía nada.

El sitio web está alojado en GitHub Pages, un servicio de GitHub, Inc. en Estados Unidos. GitHub registra la dirección IP de los visitantes y la guarda por motivos de seguridad. Las descargas también vienen de GitHub. Nosotros no vemos esas direcciones IP. Encontrarás más información en la [declaración de privacidad de GitHub](https://docs.github.com/es/site-policy/privacy-policies/github-general-privacy-statement).

Si nos escribes en GitHub, por ejemplo en un issue, lo que escribas es público. Por favor, no publiques allí contraseñas ni correos privados.

## Eliminar tus datos

Si quitas una cuenta de Barre, sus correos y su inicio de sesión desaparecen de este ordenador. Si restableces Barre, se eliminan la base de datos, todos los archivos, las claves y los tokens. En ambos casos, tus correos siguen en el proveedor. Al desinstalar Barre en Windows, se te pregunta si también quieres eliminar los correos.

No tenemos ningún dato sobre ti procedente de la aplicación. Por eso no hay nada que podamos entregarte, rectificar o eliminar. Para los datos que tengan tu proveedor de correo, GitHub o un servicio de IA, dirígete a ellos.

## Responsabilidad

Barre es software gratuito y de código abierto. Lo recibes tal como es, sin ninguna garantía, ni expresa ni implícita. Nadie promete que esté libre de errores, que sea seguro, que funcione siempre o que sirva para un fin determinado. Ningún organismo independiente ha comprobado su seguridad. No hay derecho a recibir soporte, correcciones de errores o actualizaciones, ni a que Barre o este sitio web sigan existiendo.

Usas Barre y este sitio web exclusivamente por tu cuenta y riesgo. Solo tú eres responsable de las copias de seguridad de tus correos, de la seguridad de tu ordenador y de tus contraseñas, y de comprobar si un correo importante se ha enviado o recibido de verdad. No confíes únicamente en Barre si un error pudiera causar daños.

En la medida en que la ley lo permita, queda excluida toda responsabilidad del titular del sitio web y de todas las personas que colaboran en Barre, sea cual sea su fundamento jurídico. Esto se aplica en particular a:

- correos perdidos, dañados, retrasados, mal enviados o no enviados, y datos perdidos,
- plazos incumplidos, lucro cesante, interrupción del trabajo y otros daños indirectos,
- ataques, software malicioso, correos falsificados y accesos de terceros,
- respuestas incorrectas o incompletas de una IA y errores en guías, traducciones y otros contenidos,
- fallos, cambios, costes y normas de proveedores de correo, GitHub, servicios de IA y otros,
- sitios web ajenos a los que Barre o este sitio web enlazan o con los que se conectan.

Solo subsiste la responsabilidad que la ley no permite excluir, por ejemplo en caso de dolo, negligencia grave o daños a la vida, la integridad física o la salud. Si una parte de esta sección no es válida, las demás siguen siendo aplicables. Las condiciones completas están en las licencias [MIT](https://github.com/leifiyoo/Barre/blob/main/LICENSE-MIT) y [Apache-2.0](https://github.com/leifiyoo/Barre/blob/main/LICENSE-APACHE).

## Contacto

Puedes contactar por correo con el titular de este sitio web, pero solo para asuntos importantes: privacidad, cuestiones legales y problemas de seguridad. Las solicitudes sobre privacidad reciben respuesta. Ningún otro mensaje recibe respuesta. No hay soporte por correo, ni ayuda para configurar o usar Barre, ni respuesta a publicidad, ofertas o peticiones.

Si escribes, el titular recibe tu dirección y tu mensaje. Apple los transmite y los guarda, porque la dirección es de iCloud. Solo se usan para tramitar tu solicitud. La dirección está al final de esta página.

## Cambios y detalles técnicos

Si Barre cambia, esta página también cambia. Todas las versiones anteriores son públicas en [GitHub](https://github.com/leifiyoo/Barre/commits/main/docs/privacy.md). Cada conexión que establece Barre y cómo está protegida se describe, en inglés, en [security.md](https://github.com/leifiyoo/Barre/blob/main/docs/security.md). El código fuente es abierto, así que cualquiera puede comprobarlo.

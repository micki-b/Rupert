# App Store listing (Mac), Spanish

The macOS version's texts for the **Spanish (Mexico)** localization that the iPhone app already has (the same text can go under Spanish (Spain) too). Name and subtitle are shared with the iPhone (`../ios/listing-es.md`); previews and screenshots are in `previews/es/` and `screenshots/es/` (see `listing.md`). Rioplatense ("vos"), like the app. Character limits in brackets.

## Promotional text [170]

Buscá en el texto de cada escaneo, dejá que los nuevos se nombren y archiven solos, seguí las cuentas por vencer y preguntale a Rupert. En tus propias carpetas.

## Description [4000]

Rupert es el bibliotecario de tus documentos escaneados. Trabaja directamente sobre las carpetas que ya tenés en tu Mac, en iCloud Drive, OneDrive o Google Drive: no hay nada que importar ni nada que te ate. Tus carpetas siguen siendo tu biblioteca.

ENCONTRÁ CUALQUIER COSA
- Buscá en títulos, etiquetas, notas y el texto de cada PDF, con las palabras encontradas marcadas en la página.
- Acotá una búsqueda por fecha, tipo, remitente, vencimiento y carpeta, y guardala en la barra lateral para repetirla con un clic.
- Mirá las carpetas como lista, como íconos grandes o en una galería que recorre las páginas. Espacio muestra una vista previa; Comando-K te lleva a cualquier lado.
- Tené tus documentos y carpetas favoritos en la barra lateral.

UNA BANDEJA DE ENTRADA QUE ARCHIVA SOLA
- Escaneá a la bandeja de entrada desde tu escáner o tu ScanSnap, con tu iPhone, o imprimí a Rupert desde cualquier app.
- Rupert reconoce el texto en tu Mac y sugiere título, fecha, etiquetas, de quién es, el importe, el vencimiento y la carpeta.
- Aprende de cómo archivaste documentos parecidos, y Archivar todos los seguros archiva de una vez los evidentes.
- Revisá una sugerencia y archivalo con un clic: el PDF se renombra, se mueve a su carpeta y los datos quedan guardados dentro del archivo.

SABÉ QUÉ VENCE
- Próximos vencimientos lista las cuentas y otros documentos que vencen pronto, con Resuelto, Recordármelo más tarde y Agregar al calendario.
- Notificaciones opcionales, aunque Rupert esté cerrado, y un número en el ícono del Dock.
- Sumá los importes de una selección o de una búsqueda.

MANTENELA ORDENADA
- Seleccioná varios documentos para moverlos, etiquetarlos, marcarlos con estrella, compartirlos o exportarlos juntos. Deshacer revierte el último cambio.
- Renombrá de una vez los documentos de una carpeta, a partir de su fecha y título.
- Estado de la biblioteca encuentra copias duplicadas, escaneos sin texto y documentos sin fecha o sin etiquetas, con un arreglo para cada cosa.

PREGUNTALE A RUPERT
- Preguntá con tus palabras: "¿Cuánto cobró el plomero en abril?" o "Mostrame el seguro del auto".
- Rupert busca en tu biblioteca, responde a partir de tus propios documentos y nombra la página; hacé clic para ver el pasaje.
- Usa Apple Intelligence en tu Mac de forma predeterminada, o una app gratuita como LM Studio u Ollama. También podés elegir Claude o ChatGPT; Rupert siempre muestra cuándo se usa un servicio en la nube.

TUS DOCUMENTOS SIGUEN SIENDO TUYOS
- Los títulos, las etiquetas, las fechas y los vencimientos se guardan dentro de los PDF (o en un pequeño archivo oculto al lado, para otros tipos), así que van adonde vaya el archivo y aparecen también en tu iPhone.
- El reconocimiento de texto y las sugerencias para archivar nunca salen de tu Mac.
- Los archivos solo en línea de iCloud Drive, OneDrive y Google Drive se muestran sin descargarlos.
- Sin cuenta con nosotros, sin rastreo, sin publicidad.

EN TU IDIOMA
Rupert habla español, inglés y alemán, y sigue el idioma de tu Mac. En español, el búho se pone la camiseta albiceleste; en alemán, pantalones de cuero.

Rupert es libre, gratis y de código abierto.

## Keywords [100]

`escáner,digitalizar,pdf,buscar,ocr,recibos,facturas,archivos,bandeja,etiquetas,ia,lm studio,ollama`

## What's new in 0.13.0 [4000]

Carpetas que se mantienen cifradas.

- Carpetas que se mantienen cifradas: hacé clic derecho en una carpeta y elegí Mantener cifrada... Rupert cifra los PDF que tiene, y los de sus subcarpetas, con la contraseña de tu biblioteca, y desde entonces cada PDF que archivás, movés o copiás ahí en Rupert también se cifra. Un candado chico marca la carpeta en la barra lateral. Los PDF que llegan de otra forma, por ejemplo copiados con el Finder o sincronizados desde otra computadora, aparecen en Estado de la biblioteca > Sin cifrar, con Cifrar... Un documento que sale de la carpeta sigue cifrado, y Dejar de mantener cifrada... deja los documentos como están. En una Mac sin la contraseña de tu biblioteca, Rupert te pide sus seis palabras la primera vez que archivás un PDF ahí.
- Copias duplicadas: una casilla Solo PDF deja las imágenes y otros archivos fuera de la búsqueda. Rupert recuerda la elección.
- Bandeja de entrada: hacé clic en Nombre, Sugerencia, Carpeta o Modificado arriba de la lista para ordenarla por esa columna, y otra vez para invertir el orden. Rupert recuerda la elección, y las vistas de íconos y de galería siguen el mismo orden.
- Bandeja de entrada: el encabezado muestra la carpeta de entrada como una ruta, con el servicio en el que está (iCloud Drive, OneDrive, Google Drive, Dropbox o tu Mac). Al apuntarle, muestra la ubicación completa de la carpeta.

## What's new in 0.12.1 [4000]

PDF protegidos y cifrados.

- PDF protegidos: los PDF que piden contraseña, como los resúmenes del banco, se abren en Rupert. Escribís la contraseña una vez, en Detalles o en la bandeja de entrada; Rupert la guarda en el llavero de tu Mac y la prueba con tus otros PDF protegidos. Sus páginas, su texto y la búsqueda funcionan como en cualquier otro documento, y los archivos siguen protegidos. Un candado chico los marca, y Estado de la biblioteca lista los que todavía necesitan contraseña.
- Lo que dicen los PDF protegidos queda privado: los títulos, etiquetas y notas que agregás se guardan dentro del PDF, cifrados con él, y ya no en archivos legibles al lado ni en el catálogo compartido de una carpeta en la nube. Preguntale a Rupert los muestra solo a la IA local, nunca a un modelo en la nube.
- Cifrar documentos: Cifrar... en el menú del clic derecho de un PDF lo deja ilegible en el disco y en la nube, mientras que en Rupert no cambia nada. Una sola contraseña de la biblioteca, de seis palabras, los abre a todos, también en cualquier app de PDF; Rupert la guarda en el llavero e imprime una hoja de recuperación. Quitar el cifrado... lo deshace. Tus otras computadoras con la contraseña encuentran los documentos cifrados en carpetas en la nube sin descargarlos.
- Enviar con contraseña: al enviar o exportar un documento cifrado, Rupert pregunta si la copia va con una contraseña solo para esta vez o sin protección; la contraseña de la biblioteca nunca va con ella. Compartir con contraseña... hace lo mismo con cualquier PDF.
- Los favoritos se encuentran más fácil: la estrella al lado de la ruta de una carpeta siempre se ve, cada carpeta y documento de la lista tiene una estrella tenue, y el clic derecho en una carpeta o un documento ofrece Agregar a Favoritos.
- El árbol de carpetas muestra la flecha que abre una carpeta solo en las carpetas que tienen otras carpetas.
- Los escaneos nuevos que llegan por una carpeta en la nube aparecen solos en la bandeja de entrada, sin reiniciar Rupert.
- Bandeja de entrada: con dos carpetas del mismo nombre en tu biblioteca, como Documents en iCloud Drive y en OneDrive, la búsqueda de carpetas de Archivarlo ya no traba la ventana, y cada una se nombra por dónde está: Documents (iCloud Drive), Documents (OneDrive).
- Bandeja de entrada: Espacio muestra el escaneo seleccionado en el visor de páginas, como en la biblioteca.

Actualizá Rupert en todas tus computadoras: las versiones anteriores todavía guardan copias legibles de lo que agregás a los PDF protegidos.

## What's new in 0.11.0 [4000]

Búsqueda por significado.

- Búsqueda por significado: las búsquedas también encuentran documentos que dicen lo mismo con otras palabras o en otro idioma ("Kfz-Versicherung" encuentra tu seguro del auto). Aparecen como Relacionados, debajo de los que tienen tus palabras. Activala en Configuración > Búsqueda: Rupert descarga una sola vez un modelo pequeño y lo usa en tu Mac, así tus documentos nunca salen de ella.
- Preguntale a Rupert también encuentra documentos por significado.
- Con Próximos vencimientos o Estado de la biblioteca abiertos, el campo de búsqueda busca ahí.
- Una "x" al lado de una fecha de vencimiento la quita, en la bandeja de entrada y en Detalles.
- Configuración y Ayuda, abajo a la izquierda de la ventana, ahora son íconos.

## What's new in 0.10.2 [4000]

Pequeñas correcciones.

- Una "x" al lado de una fecha de vencimiento la quita, en la bandeja de entrada y en Detalles.
- Configuración y Ayuda, abajo a la izquierda de la ventana, ahora son íconos.
- El menú Mostrar de Próximos vencimientos se ve como los filtros de búsqueda de arriba.
- Próximos vencimientos y las búsquedas guardadas también están en el iPhone.

## What's new in 0.10.1 [4000]

Pequeñas correcciones.

- Una "x" al lado de una fecha de vencimiento la quita, en la bandeja de entrada y en Detalles.
- Configuración y Ayuda, abajo a la izquierda de la ventana, ahora son íconos.

## What's new in 0.10.0 [4000]

Una biblioteca más inteligente: vencimientos y avisos, búsquedas guardadas, un control de salud y una bandeja de entrada que aprende.

- De, importe y vencimiento: Rupert sugiere de quién es un documento, su importe y cuándo vence, y suma los importes de una selección o una búsqueda.
- Próximos vencimientos: los documentos que vencen pronto, con Resuelto, Recordármelo más tarde y Agregar al calendario. Notificaciones opcionales y un contador en el ícono del Dock.
- Búsquedas guardadas en la barra lateral: un clic repite una búsqueda.
- Estado de la biblioteca: encontrá copias duplicadas y comparalas lado a lado, reconocé el texto de escaneos viejos y completá fechas y etiquetas que faltan.
- La bandeja de entrada aprende de cómo archivaste documentos parecidos, y Archivar todos los seguros archiva los evidentes de una vez.
- Una bandeja de entrada en iCloud Drive u OneDrive funciona con escaneos solo en línea.
- Correcciones.

## What's new in 0.9.0 [4000]

Trabajá con muchos documentos a la vez.

- Seleccioná varios: Comando-clic o Mayúscula-clic, y después movelos, etiquetalos, marcalos con estrella, compartilos, exportalos o mandalos a la papelera juntos.
- Ordená la lista por cualquier columna y acotá las búsquedas por fecha, tipo y lugar.
- Deshacer: Edición > Deshacer (Comando-Z) revierte el último movimiento, archivado, cambio de nombre o de etiquetas.
- Apertura rápida: Comando-K te lleva a cualquier carpeta, documento, etiqueta o comando. Con la barra espaciadora ves el documento seleccionado.
- Las palabras buscadas aparecen marcadas en la página, Comando-F busca palabras en un documento y Preguntale a Rupert dice de qué página sale una respuesta; hacé clic para ver el pasaje.
- Exportar...: copias de documentos en un zip o una carpeta, con una lista para una planilla.
- Una vista previa de la página en Detalles mientras navegás, y una vista previa de tamaño ajustable en la bandeja de entrada.
- Columnas de la lista que podés agrandar, mover, mostrar y ocultar, con estrellas también para las carpetas.
- Búsquedas más rápidas en documentos largos, y correcciones.

## What's new in 0.8.0 [4000]

Más formas de traer documentos a la bandeja de entrada: escaneá con el iPhone, imprimí en Rupert o importá muchos archivos de una vez.

- Escanear con el iPhone: hacé clic en Escanear... en la bandeja de entrada, después en Escanear con el iPhone..., y elegí Escanear documentos debajo de un iPhone o iPad cercano. El PDF va directo a la bandeja de entrada. O escaneá con la app de Rupert en tu iPhone o teléfono Android: apuntá la cámara al código en la misma ventana.
- Imprimir en Rupert: activalo en Configuración > Bandeja de entrada y después elegí Archivo > Imprimir > PDF > Guardar en Rupert en cualquier app.
- Importar a la bandeja de entrada...: traé muchos archivos y carpetas de una vez. Los documentos que ya están en tu biblioteca no se copian de nuevo.
- Rupert ya no escanea desde escáneres de red por su cuenta. El software de escáner que guarda en la carpeta de la bandeja de entrada sigue funcionando.

## What's new in 0.7.0 [4000]

Cambiá el nombre de muchos documentos de una vez y enviá documentos por Mail, Mensajes o AirDrop.

- Cambiar el nombre de documentos: clic derecho en una carpeta > Cambiar el nombre de documentos... Los nombres nuevos salen de la fecha y el título de cada documento. Cambiá uno y Rupert nombra los demás de la misma manera, con IA local si hace falta. Revisá la lista de antes y después y cambiá los nombres; Deshacer los devuelve.
- Compartir... y Enviar por correo...: clic derecho en un documento, o los botones en los detalles y en la bandeja de entrada. Un PDF va sin tus notas, salvo que las incluyas en Configuración > Biblioteca.
- El botón de Preguntale a Rupert ya no tapa los botones de la bandeja de entrada en una ventana chica.
- Arrastrar un documento afuera y volver ya no deja una copia.

## What's new in 0.6.1 [4000]

<!-- The stores never got 0.6.0 (only GitHub did); this is its text. -->

Una bandeja de entrada más amplia, la configuración en su propia ventana, y renombrar, arrastrar hacia afuera y un visor de páginas.

- Bandeja de entrada: los escaneos que esperan ocupan el centro de la ventana, con un campo de búsqueda y las vistas Lista, Íconos grandes y Galería. La página del escaneo elegido queda arriba de Archivarlo.
- Elegir la carpeta: Archivarlo muestra la ruta completa. Escribí para buscar entre todas tus carpetas, o recorrelas como un árbol y creá ahí una carpeta nueva.
- Visor de páginas: hacé clic en una página para verla en grande. Acercá, movete por ella y pasá las páginas.
- Renombrá documentos y carpetas en Rupert: clic derecho > Renombrar..., o seleccioná uno y apretá Return.
- Arrastrá documentos fuera de Rupert hasta Mail, Mensajes o el Finder; reciben una copia.
- La configuración se abre en su propia ventana, con sus partes en una barra lateral y un campo de búsqueda.
- Arrastrá el borde entre columnas para ensanchar o angostar la barra lateral, los Detalles o el formulario de la bandeja.
- Los documentos que están solo en línea en iCloud Drive, OneDrive y Google Drive muestran una imagen de su primera página.
- Detené y reanudá la indexación desde la barra de estado, y hacé clic derecho en una carpeta > Indexar esta carpeta.

## What's new in 0.5.2 [4000]

Preguntale a Rupert encuentra más e inventa menos, y las sugerencias de la bandeja de entrada se explican en tu idioma.

- Preguntale a Rupert: si una búsqueda no encuentra nada, Rupert prueba de nuevo con menos palabras y, si preguntás en español o alemán, con las palabras en inglés, porque los documentos muchas veces están en otro idioma que la pregunta.
- Con Apple Intelligence, Rupert lee el documento antes de decir cuánto costó algo, contesta en el idioma de tu pregunta y busca en vez de preguntarte a qué documento te referís.
- Sugerencias de la bandeja de entrada: el motivo breve debajo de la carpeta sugerida ahora está en el idioma de Rupert. El título sugerido queda en el idioma del documento, porque se convierte en el nombre del archivo.

## What's new in 0.5.1 [4000]

Rupert ahora habla español y alemán, funciona con Apple Intelligence y te deja mover documentos y arrastrar otros nuevos.

APPLE INTELLIGENCE E IA LOCAL
- En una Mac con Apple Intelligence (macOS 26 o posterior), las sugerencias de la bandeja de entrada y Preguntale a Rupert usan el modelo integrado de Apple: no hay nada que instalar y nada sale de tu Mac. En esas Mac, Rupert empieza con él.
- O usá cualquier app que ejecute modelos de IA en tu Mac, como LM Studio u Ollama: Configuración > IA local tiene ajustes listos para las dos.
- Rupert te dice dónde corre la IA local: en esta Mac, en otra computadora de tu red o en otro lado. Una dirección fuera de tu red cuenta como servicio en la nube: Preguntale a Rupert muestra el símbolo de la nube y las sugerencias de la bandeja no la usan.
- Los modelos que razonan tienen más lugar para las sugerencias, y un mensaje claro si igual no les alcanza.

ESPAÑOL Y ALEMÁN
- Pantallas, menús, mensajes y ayuda en español (como se habla en Argentina) y en alemán. Rupert sigue el idioma de tu Mac; en Configuración > Idioma podés elegir otro. Preguntale a Rupert responde en el idioma en que le escribís.
- En español, el búho se pone la albiceleste; en alemán, lederhosen.

MOVER Y ARRASTRAR
- Mové documentos y carpetas arrastrándolos a una carpeta, o con clic derecho > Mover a.... Sus datos van con ellos y nunca se reemplaza nada.
- Soltá archivos del Finder o de otra app sobre una carpeta para copiarlos ahí, con sus nombres y fechas. Soltalos sobre Bandeja de entrada y Rupert los lee y te sugiere dónde archivarlos, como un escaneo nuevo.

TAMBIÉN NUEVO
- Las carpetas de Google Drive (Google Drive para computadoras) funcionan como iCloud Drive y OneDrive: los archivos solo en línea se muestran sin descargarlos.
- Una estrella en cada documento: en la lista, los íconos, la galería y los resultados de búsqueda, un clic lo marca como favorito.
- Hacé clic en la nube de un documento solo en línea para descargar ese archivo; después Rupert lee su texto.

CORREGIDO
- Abrir, Mostrar en el Finder y Mostrar en Rupert del menú contextual vuelven a funcionar.
- El menú ... de una carpeta ya no se sale de la ventana cuando su ruta es larga.
- Preguntale a Rupert muestra enseguida el modelo elegido en Configuración > Asistente.

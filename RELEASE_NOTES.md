# Release Notes — Prisma

Registro de cambios y versiones de Prisma.

## [2.0.4] - 2026-12-30

Fondos Vivos corrige el cálculo de dimensiones y escala DPI en configuraciones multimonitor o con pantallas clonadas, mantiene la superficie web sincronizada con el contenedor del escritorio y retrasa el arranque automático hasta que la sesión interactiva de Windows se desbloquea. Se corrige además un interbloqueo entre el hilo monitor de fondos y el hilo principal de la interfaz mediante consultas directas al HWND en caché y operaciones de ventana asíncronas.

Quick Look añade compatibilidad con RustyFiles tanto por lectura de selección vía `state_api` (incluyendo detección de ventanas `GPUI::Window`) como mediante servidor del pipe estándar `QuickLook.App.Pipe`, junto con una opción configurable para habilitar o desactivar la navegación circular. El guardado de HTML completo sin recorte a 32 KB, la visibilidad del botón de maximizar y los tooltips translúcidos adaptados al tema quedan integrados en esta versión.

En audio, el ecualizador incorpora un selector de salida con bloqueo configurable mediante atajo local (`Ctrl + Mayús + B`) y global (`Ctrl + Mayús + Alt + B`), mientras que la transmisión de audio al teléfono prioriza el enlace USB y mantiene Wi-Fi como respaldo. Los controles de vídeo de Quick Look y del reproductor completo incorporan un degradado más suave bajo la barra de progreso.

La bandeja superior Synapse amplía sus destinos orbitales para enviar archivos directamente a Luna Fetch, Gallery-DL y Prisma Upscaler, ocultándose automáticamente si se solicita ante pantalla completa. El capturador de pantalla suma un menú contextual rápido para cambiar modo, intención, deshacer/rehacer y guardar. Configuración reorganiza los ajustes de herramientas, densidad de cuadrícula Bento y Quick Look, y el instalador incorpora la escala corregida en la confirmación de salida.

## [2.0.3] - 2026-11-09

Synapse permite cuatro elementos fijados, reserva la quinta casilla para temporales y muestra el progreso de envío. Se corrigen animaciones de progreso y se incorpora la pausa automática de fondos vivos ante ventanas maximizadas o a pantalla completa.

## [2.0.2] - 2026-11-02

Prisma amplía la integración del servicio de letras en línea con auditoría y trazabilidad por identidad: los aportes sincronizados o de texto plano conservan su historial, recibos y reintentos asociados a la cuenta activa, evitando degradaciones accidentales a envíos anónimos si la sesión no está verificada. El editor de letras distingue con claridad la publicación de una letra nueva frente a la asociación con una obra existente, permitiendo la publicación y sincronización inmediata de coincidencias exactas, además de mantener la búsqueda y visualización de letras tanto en modo anónimo como identificado.

Configuración reúne la cuenta Biglex J y los interruptores independientes de Letras y Wallpapers en la nueva sección Ecosistema Online, organizando el perfil a la izquierda y los servicios a la derecha y retirando la selección innecesaria de servidor manual. El perfil muestra el nombre y la foto guardados en la web con Google como método de acceso, incorpora retorno asistido desde el navegador (`native-return`) con cierre automático de la pestaña OAuth, mantiene sesiones independientes entre Prisma y Prisma Dev, permite cancelar intentos de inicio de sesión y solicita confirmación con diálogo compartido al cerrar sesión.

El catálogo de fondos vivos y wallpapers de Aurora se conecta directamente mediante peticiones autenticadas nativas y añade filtros combinables de formato y visibilidad: General (predeterminado), Mostrar todo, Premium y contenido para adultos (+18). La galería respeta las autorizaciones otorgadas por el servidor a la cuenta iniciada, ofrece reinicio rápido de filtros y garantiza que las búsquedas y selecciones no expongan credenciales en el cliente web.

La vista de Configuración optimiza su ergonomía reubicando el bloque de Barra de Progreso hacia el final de la lista de ajustes e igualando el espaciado superior en la gestión de carpetas, mientras que todos los interruptores y controles interactivos eliminan recuadros nativos y adoptan estados de pulsación redondeados y fluidos conforme al sistema de diseño Material 3 Expressive.


## [2.0.1] - 2026-11-01

El editor de etiquetas de audio estrena una distribución ergonómica 60/40 que amplía la carátula al 40% del ancho con visualización 1:1, integra los detalles técnicos en la pestaña General y organiza los metadatos en una columna limpia con disposición a dos columnas para género y año de lanzamiento. La pestaña de letras añade un acceso directo a la sincronización interactiva, mientras que la búsqueda en línea permite consultar y seleccionar carátulas, títulos y álbumes en Apple Music y Deezer antes de aplicar los cambios en el archivo.

La reproducción y el editor de letras se conectan al servicio público de biglexj.com para buscar coincidencias oficiales, alternar entre texto simple y versiones con tiempos sincronizados, y conservar LRCLIB como fuente alternativa. Los controles de selección desplegable adoptan el lenguaje Material 3 Expressive con chevrones SVG tonales, radios redondeados y menús consistentes con la paleta activa.

Fondos Vivos incorpora la cesión automática del escritorio entre las ediciones del sistema para suspender y reactivar composiciones dinámicas sin conflictos, junto con un interruptor unificado para alternar carpetas en rotación. Quick Look expande la información de carpetas con el conteo de archivos, tamaño total acumulado y desglose de imágenes, vídeos y documentos.

La bandeja flotante Synapse optimiza la recepción de imágenes arrastradas desde navegadores sin respaldo local y asegura compatibilidad con lápiz óptico bajo Windows Ink. Se corrige la captura de entrada en tarjetas musicales para garantizar clics y arrastres fluidos, y el entorno de desarrollo evita vigilar archivos temporales bloqueados.

## [2.0.0] - 2026-10-26

Fondos Vivos permite reproducir vídeos, imágenes y GIF desde varias carpetas detrás de los iconos del escritorio. La composición de Aurora incorpora 17 escenarios y 8 efectos, ambientes y partículas independientes, controles por capa, efectos que responden al clic y Parallax. Vídeos e imágenes pueden mantenerse separados o combinarse en la rotación.

La bandeja superior Synapse recibe archivos, texto y enlaces, conserva hasta cinco elementos y admite fijados, copia con doble clic, guardado sin sobrescrituras y envío a Super Gallery. El teléfono también puede utilizarse como salida de audio, con un aviso flotante y el atajo Shift + T. Inicio incluye un widget conectado a la reproducción de música.

El capturador combina imagen y vídeo, edición directa del recorte y copia al portapapeles. La grabación captura una región fija del escritorio con selección de codificador de hardware o CPU, audio del sistema y micrófono, controles flotantes y atajos de guardado. Una ventana debe permanecer visible dentro de la región capturada. El recorte de vídeo sin recodificar conserva el flujo y ajusta el corte al fotograma clave correspondiente.

El renombrador incorpora detección de conflictos, numeración que evita destinos ocupados, selección acumulativa con Shift al soltar y recuperación ante errores. Se acumulan mejoras de Quick Look, reproducción de vídeo, historial, favoritos, barra lateral y Acerca de, junto con compatibilidad visual para ElyX, JPEG XL y AVIF. Prisma Upscaler conserva su integración como herramienta del ecosistema, con capacidades sujetas al motor y hardware disponibles.

La personalización añade temas, acentos y colores hexadecimales, y 16 estilos de barra de progreso. La conexión oficial de Aurora y la comprobación de actualizaciones usan Aurora y GitHub. El nuevo instalador Inno de Windows incorpora el diseño turquesa acordado, botones de navegación de 26 píxeles lógicos de alto y confirmaciones de salida antes y después de instalar.

Para migrar desde la edición con instalador NSIS, desinstala esa edición antes de instalar la nueva. El procedimiento está documentado en [la guía de migración](https://github.com/biglexj/Prisma/blob/v2.0.0/packaging/windows/MIGRATION.md).

## [1.1.8] - 2026-10-19 · No publicada (integrada en 2.0.0)

Prisma incorpora un capturador de pantalla inteligente con detección automática de ventanas, selector de región rectangular y captura de pantalla completa. La experiencia incluye una barra flotante de herramientas con anotaciones fluidas (pincel, flecha directriz, marcos rectangulares y circulares, y cuadro de texto interactivo), atajos para las herramientas y copia directa al portapapeles. Una nueva tarjeta independiente de Formato de Capturas permite elegir PNG (predeterminado), WebP, JPG o ElyX experimental; la preferencia se comparte con los fotogramas de vídeo y conserva por separado la carpeta de destino de estos.

La biblioteca y el visor multimedia extienden su compatibilidad visual de última generación mediante un decodificador nativo en Rust para el formato de compresión ElyX (`.elx`) basado en ondículas CDF 5/3 y espacio de color YCoCg-R, junto con decodificación directa de archivos JPEG XL (`.jxl`) e imágenes AVIF. Prisma genera automáticamente miniaturas ultrarrápidas y permite previsualización cinemática completa sin requerir códecs externos en el sistema operativo.

La nueva salida de audio «Usar el teléfono como altavoz» conecta Prisma con Super Galería en tu dispositivo móvil sin necesidad de ingresar códigos PIN, escanear códigos QR ni configurar direcciones IP manuales. El audio de Windows y la reproducción interna de Prisma se transmiten de forma continua al teléfono con cifrado de baja latencia, reconexión automática en segundo plano y controles directos desde el Ecualizador, acompañados de sincronización de metadatos, título, artista y carátula en la notificación móvil.

La suite Prisma Upscaler amplía su alcance mediante motores espaciales de alto rendimiento adaptados a múltiples fabricantes de GPU. Se integran AMD FidelityFX Super Resolution 1 (con escalado EASU y filtrado RCAS) y NVIDIA Image Scaling (NIS) para procesamientos ultrarrápidos en GPUs AMD, NVIDIA o Intel con escalas de 1x (enfoque puro) a 4x, complementados por adaptadores para RTX Video Super Resolution y DLSS en hardware compatible, junto a la biblioteca neuronal local de alta fidelidad.

El guardado y sobrescritura de imágenes despliega un indicador visual de procesamiento fluido y desacopla la sincronización secundaria para cerrar el editor inmediatamente y abrir la vista previa fresca del archivo generado. Las galerías y colecciones recalculan de inmediato las proporciones en la cuadrícula bento ante cambios de orientación, el visor añade acceso directo al conversor multimedia mediante el atajo «V», y las vistas de Historial y Favoritos depuran automáticamente referencias a archivos inaccesibles o eliminados. Quick Look mejora su cabecera compacta para mostrar título, resolución, formato y peso sin comprimir los controles en ventanas estrechas.

- **Instalador de Windows modernizado (Inno Setup)**: El instalador EXE de Windows se genera ahora con la plantilla propia de Biglex en Inno Setup, con una pantalla única de entrada (presentación, ruta editable y botón principal), progreso y éxito nativos, tema claro/oscuro automático según Windows, esquinas nativas de Windows 11 e ícono centrado. La instalación es por usuario y sin elevación, la actualización se aplica en el mismo directorio (`%LOCALAPPDATA%\Programs\Prisma`) sin instalar en paralelo, y la coexistencia con el instalador anterior (NSIS de Tauri) queda documentada en `packaging\windows\MIGRATION.md`.


## [1.1.7] - 2026-10-01

Prisma 1.1.7 incorpora un comparador multimedia que se adapta al modo claro, al modo oscuro y a los colores del tema. Las tarjetas, los selectores y los controles mantienen una apariencia coherente con el resto de la aplicación. El arrastre de archivos incorpora vistas previas para imágenes, vídeos y música.

El panel flotante de escritorio controla el volumen global de Windows y muestra una tarjeta multimedia cuando hay reproducción activa. Incluye controles de transporte, acceso a la aplicación de origen y un indicador animado de reproducción. Se oculta después de dos segundos sin interacción y aparece al ajustar el volumen o usar los controles manuales, sin interrumpir con avisos cada cambio automático de canción.

La reproducción musical mejora la continuidad entre colas, incluido el regreso de la última a la primera cuando está activado el bucle. La ubicación del archivo se presenta de forma estable y los mensajes se ajustan al contenido musical. Las salidas de audio conservan sus ajustes de volumen y retardo, y el acceso global a su control utiliza Ctrl + Alt + Mayús + P.

El conversor permite abrir imágenes y reproducir los resultados de audio y vídeo al finalizar. El editor de imágenes mejora el guardado y la elección del formato de salida. También se refinan los indicadores del ecualizador, con un botón de encendido de color definido y sin sombras exteriores extensas.

Los envíos a Super Galería pueden continuar en segundo plano mientras utilizas Prisma. Un indicador permite seguir su avance y volver al detalle de la transferencia cuando lo necesites.

## [1.1.6] - 2026-09-27

### Resumen
**Prisma v1.1.6** expande sustancialmente la ergonomía, versatilidad y presencia audiovisual de la suite con la llegada de la **navegación secuencial multiformato** en Quick Look, el **encolado inteligente de música externa** y la **identidad nativa de Prisma en el panel multimedia de Windows (SMTC)**. Ahora es posible explorar de forma continua todas las imágenes, vídeos, pistas de audio y documentos de una misma carpeta usando atajos de teclado o botones flotantes laterales, manteniendo la vista previa activa y sin pérdida de contexto. Al abrir una canción desde el Explorador de Windows o mediante «Abrir en Prisma», la aplicación reconoce el entorno de la pista, escanea de manera silenciosa las canciones vecinas y organiza una cola de reproducción nombrada según la carpeta contenedora, situando el tema elegido en primer lugar para una escucha continuada y circular.

La integración con el sistema operativo alcanza un nuevo estándar de refinamiento mediante **sincronización nativa SMTC (System Media Transport Controls)** vinculada directamente al proceso `prisma.exe`. Los controles de volumen y la superposición multimedia de Windows 10 y 11 exhiben ahora el nombre oficial de Prisma, la pista en reproducción y la carátula original del álbum extraída dinámicamente en alta definición, erradicando cualquier proceso genérico de navegador. Esta experiencia se complementa con un **botón interactivo de silencio** en la barra inferior de previsualización (con memoria del nivel anterior, icono dinámico y atajo `M`), acentos tonales coordinados en la barra de progreso y una **paleta cromática adaptativa estabilizada** que preserva fielmente los tonos de la carátula mientras una pista permanezca cargada, sin saltos de color al pausar o reanudar.

La experiencia multitarea se fortalece mediante el **perfeccionamiento integral del modo fijado (*Pin Always-on-Top*)** en Quick Look. La vista previa puede fijarse al frente con el botón dedicado o el atajo `P`, permaneciendo visible por encima de cualquier otra aplicación sin cerrarse inesperadamente al escribir, cambiar de foco o interactuar con el sistema operativo. Además, la ventana fijada se actualiza dinámicamente al pulsar la barra espaciadora sobre otro archivo en el Explorador de archivos sin necesidad de reabrirla, y se elimina todo tipo de parpadeo visual o recentrado involuntario al previsualizar clips de vídeo de alta definición en contenedores MKV.

La suite visual y de proyección cinemática recibe un salto en ergonomía con la incorporación de **copia directa al portapapeles** (`Ctrl + C` o menú de opciones) tanto en el visor de imágenes como en la galería, facilitando compartir capturas y fotografías de inmediato en aplicaciones externas. Asimismo, se perfecciona la inmersión del usuario: los visores de imágenes y vídeo cuentan ahora con un auto-ocultamiento limpio de controles tras 3 segundos de inactividad del cursor (garantizado en cualquier relación de aspecto e imágenes panorámicas 16:9), desvanecimiento instantáneo al hacer clic sobre áreas libres y atajos canónicos unificados con flechas solas para navegar de archivo y `Mayús + Flechas` para saltos de 10 segundos, respaldados por indicadores flotantes OSD universales fijados al marco de la ventana y preservación ininterrumpida de reproducción en Picture-in-Picture al cerrar la vista principal.

Por último, se perfecciona la experiencia acústica y la portabilidad del binario con un motor de **verificación y fidelidad de señal en tiempo real para el Ecualizador y DSP de Audio** junto a un **empaquetado universal autónomo con librerías de soporte integradas**. El espectro dinámico animado se activa de forma reactiva y exclusiva ante sonido real verificado en Rust WASAPI (tanto en reproducción interna de música/vídeo como en transmisiones externas de YouTube o TikTok), entrando en reposo plano absoluto a 3px y sin brillo al pausar el audio. Los controles de vídeo se reorganizan con el botón de ecualización en el centro superior y el selector de pistas de audio junto a la cola con estilos Material 3 Expressive, complementado por la inclusión de `libunwind.dll` en el instalador para garantizar arranque inmediato y seguro en cualquier equipo con Windows.

### Detalles
- **Identidad SMTC Nativa de Prisma y Portadas en Alta Definición**:
  - Integración directa en el backend nativo con la API System Media Transport Controls de Windows sobre la ventana principal de Prisma (`prisma.exe`), eliminando identificadores genéricos de navegador o procesos WebView en el overlay del sistema.
  - Extracción y rotación de arte de carátula en alta resolución desde metadatos ID3/FLAC para proyección nítida en el control flotante multimedia y panel de volumen de Windows 10 y 11.
  - Sincronización continua y sin latencia de estados de reproducción (reproducir, pausar, detener, anterior, siguiente).
- **Ergonomía de Volumen, Paleta Cromática y Transporte**:
  - Botón interactivo de alternancia rápida de silencio (`.preview-volume-btn`) en la barra inferior de previsualización, con persistencia y memoria del volumen previo, transición al icono `volume-mute` en ganancia 0% y atajo de teclado canónico `M`.
  - Desacoplamiento de teclas multimedia de volumen de hardware (`VolumeUp`, `VolumeDown`, `Mute`) para operar con total exclusividad sobre el volumen maestro de Windows.
  - Acento tonal coordinado (`activeColor={palette?.accent}`) en la barra de progreso de reproducción (`MediaProgressBar`).
  - Estabilización cromática del tema dinámico de álbum: la paleta adaptativa permanece fijada a la pista cargada sin parpadeos ni reinicios bruscos de color al pausar o reanudar el audio.
  - Eliminación de bloqueos y parpadeo de opacidad en botones de transporte (play/pause/anterior/siguiente) desacoplando el estado `busy`.
  - Conmutación selectiva de Volume OSD: restringido exclusivamente a reproducción de vídeo nativo, manteniendo la reproducción musical completamente limpia y sin avisos invasivos.
- **Empaquetado Universal y Portabilidad del Binario**:
  - Inclusión nativa de `libunwind.dll` en el paquete de distribución e instalador NSIS de Prisma, garantizando despliegue autónomo y erradicando errores de dependencias dinámicas faltantes en instalaciones limpias de Windows.
- **Ergonomía de Reproducción, Colas y Controles de Vídeo**:
  - Reubicación ergonómica del botón del Ecualizador en la cabecera del reproductor de vídeo (en el centro, entre Favoritos y Papelera).
  - Selector de pistas de audio reposicionado junto a la cola en el extremo inferior derecho; botón de captura de fotogramas en el lateral inferior izquierdo.
  - Eliminación de bordes y destellos en elementos activos de la cola de reproducción en `playback-queue.css`, implementando interacción táctil limpia de Material 3 con micro-escalado suave.
  - Preservación ininterrumpida de reproducción en Picture-in-Picture (PiP) al cerrar o minimizar la ventana principal.
- **Fidelidad y Verificación Acústica en el Visualizador DSP**:
  - Activación reactiva del visualizador de espectro gobernada por detección de amplitud real (`peak_amp >= 0.0025` ~ -52 dB en Rust WASAPI) para sincronizar únicamente ante sonido verificado (música, vídeo, YouTube, TikTok o audio del sistema).
  - Modo inactivo completamente apagado: barras planas de reposo a 3px en la línea base sin brillo ni oscilación al pausar o detener la reproducción.
  - Limpieza visual del indicador de factor Q en el ecualizador paramétrico eliminando etiquetas de formato crudo.
- **Gestión Avanzada en Colección de Favoritos**:
  - Badge interactivo de corazón en hover y menú contextual anticlic para desmarcar o gestionar pistas de audio, imágenes y vídeos de forma inmediata, con soporte resiliente incluso para archivos inexistentes o movidos en disco.
- **Navegación Secuencial Multiformato en Quick Look**:
  - Exploración continua de todos los medios compatibles de la carpeta (imágenes, vídeos, pistas de audio, texto plano, Markdown y PDF) sin cerrar la ventana.
  - Navegación bidireccional fluida con atajos de teclado (`Flecha Izquierda` / `Flecha Derecha`, `Re Pág` / `Av Pág`).
  - Botones flotantes laterales discretos en pantalla con respuesta suave al pasar el cursor para navegación táctil o con ratón.
  - Invalidación dinámica de caché para reflejar modificaciones en archivos al instante sin mostrar miniaturas desactualizadas.
- **Encolado Inteligente de Música de Carpeta Externa**:
  - Detección automática de pistas de música al reproducir un archivo de audio externo desde el sistema operativo.
  - Generación instantánea de una cola de reproducción con el nombre de la carpeta contenedora, descartando archivos no musicales y subcarpetas.
  - Inicio inmediato del tema seleccionado como pista #1, manteniendo el resto de canciones en orden natural y con ciclo de reproducción continuo.
- **Copia Directa al Portapapeles y Ergonomía en Visores**:
  - Copia instantánea de la imagen actual al portapapeles mediante botón central en cabecera, opción en menú de herramientas o atajo `Ctrl + C`.
  - Acción «Copiar imagen» disponible en el menú contextual de tarjetas en la galería visual.
  - Ocultamiento automático de barras y controles tras 3 segundos de inactividad, con soporte universal para formatos anchos 16:9 y verticales.
  - Desvanecimiento reactivo inmediato de herramientas al hacer un clic en el lienzo libre sin arrastre.
- **Proyección de Vídeo con OSDs Universales y Atajos Canónicos**:
  - Atajos de navegación rápidos: `←` / `→` para saltar de vídeo (como `P` / `N`) y `Mayús + ←` / `Mayús + →` para salto temporal de 10s.
  - Indicador flotante Seek OSD (-10s / +10s) con rebote direccional y transparencia sutil, anclado a los laterales de la ventana sin invadir el fotograma del vídeo en formatos verticales o cuadrados.
- **Modo Fijado (*Pin Always-on-Top*) Robusto y Blindaje en Vídeo**:
  - Fijación permanente de la ventana de Quick Look en primer plano sin cerrarse al cambiar de ventana o teclear en otras aplicaciones.
  - Actualización reactiva de la vista previa al seleccionar otro elemento y presionar la barra espaciadora en el Explorador de Windows.
  - Prevención de estados inactivos o bloqueos de ventana al ocultar la vista previa fijada.
  - Eliminación absoluta de parpadeos y recentrados de ventana al abrir vídeos en contenedores MKV mediante análisis de dimensiones en segundo plano.
- **Reinicio Seguro desde la Bandeja del Sistema (*System Tray*)**:
  - Acción «Reiniciar Prisma» en el menú de la bandeja con ciclo de reinicio desacoplado.
  - Liberación garantizada de bloqueos de instancia para asegurar un relanzamiento limpio e instantáneo.

## [1.1.5] - 2026-09-20

### Resumen
**Prisma v1.1.5** introduce mejoras sustanciales en ergonomía, continuidad de trabajo y respeto a la atención del usuario. Por un lado, optimiza el flujo de redacción y notas integrando la delegación fluida de edición desde Quick Look hacia el editor integrado de la suite: al editar cualquier documento Markdown o de texto plano, la acción transfiere el archivo directamente al entorno de edición en vista dividida (*split-screen*) o código fuente con foco reactivo inmediato. Por otro lado, revoluciona la experiencia con **Aurora Synapse** al recibir archivos desde el teléfono móvil u otros dispositivos LAN; Prisma ahora resguarda los contenidos en segundo plano y emite notificaciones nativas de escritorio en Windows sin desminimizar ni robar el foco de la pantalla de manera invasiva, incorporando además la opción «Enviar con Aurora Synapse» en el menú contextual del Explorador de Windows para compartir archivos al instante.

### Detalles
- **Delegación de Edición Quick Look → Editor Integrado**:
  - Transferencia instantánea desde la cabecera y barra de Quick Look al editor de Prisma en modo edición.
  - Sincronización transparente de foco en el área de texto para comenzar a escribir o pegar (`Ctrl + V`) de inmediato.
  - Atajo rápido `Ctrl + S` para guardado directo y confiable en disco de los cambios efectuados.
  - Estado de vista previa enriquecido para documentos vacíos con botón directo para redactar o insertar contenido.
- **Recepción no Invasiva en Aurora Synapse**:
  - Eliminación de la apertura forzada y reproducción automática intempestiva al recibir archivos por LAN.
  - Sincronización silenciosa de las bibliotecas de música, fotos y vídeos al completar la transferencia.
  - Notificaciones nativas de escritorio en Windows informando nombre, peso y guardado en Descargas.
  - Apertura consentida y suave mediante la cápsula flotante integrada al pulsar «Abrir».
- **Integración con el Explorador de Windows («Enviar con Aurora Synapse»)**:
  - Registro de comando en el menú contextual de Windows (`--synapse-send`) para transmitir cualquier archivo a dispositivos móviles en red LAN con un solo clic.

## [1.1.4] - 2026-09-18

### Resumen
Presentamos **Prisma v1.1.4**, una actualización mayor enfocada en la evolución del **Comparador Multimedia**, la ergonomía multitarea y la solidez integral del sistema. El comparador ahora soporta de forma nativa la confrontación dual y en cuadrícula tanto de **vídeos sincronizados** como de **pistas de audio y música**, incorporando una barra de transporte unificada, visualización de carátulas con vinilo animado y la tecnología **Hover Audio Focus** para alternar el sonido al vuelo con solo mover el cursor. Para garantizar máxima estabilidad, se introduce una **restricción estricta por tipo de medio** que previene cualquier colisión entre imágenes, vídeos y audios, adaptando dinámicamente las ranuras, el explorador y la biblioteca. Asimismo, se perfecciona la **Instancia Múltiple Flotante (Pin)** en Quick Look para mantener medios al frente sin saturar la barra de tareas de Windows, se añade un **Blindaje Integral de Renderizado** ante errores de decodificación, soporte optimizado para clips **QuickTime `.mov`**, la opción de salvaguarda **«Reiniciar Prisma»** en la bandeja del sistema y una corrección clave de resiliencia en el **Buscador de Duplicados**.

### Detalles
- **Comparador Multimedia Universal (Vídeos Sincronizados, Música e Imágenes)**:
  - Soporte de vídeo sincronizado: reproducción dual simultánea con barra flotante de transporte unificada (Play/Pausa, scrubber de posición temporal, control de velocidad 0.5x–2x y reinicio).
  - Comparativa de audio y música: reproducción de pistas con carátula de álbum embebida, disco de vinilo giratorio y espectro de ecualización reactivo en tiempo real.
  - Tecnología *Hover Audio Focus*: conmuta el foco sonoro instantáneamente entre ranuras al pasar el cursor sobre cualquier medio reproducible, silenciando el elemento secundario sin desincronizar el tiempo de reproducción.
  - Restricción estricta por tipo de medio: el primer archivo añadido determina el formato exclusivo de la sesión (imagen con imagen, vídeo con vídeo o audio con audio), impidiendo colisiones y adaptando automáticamente las ranuras vacías, las pestañas del selector de biblioteca y los filtros del Explorador de Windows.
  - Integración en reproductor de vídeo: acceso directo al comparador con la tecla `C`, menú de *Herramientas* o clic derecho para enfrentar clips al instante con pausa automática.
  - Botón de cierre global (X): disponible permanentemente en la cabecera tanto con un elemento en espera como en comparativas completas para un retorno ágil.
- **Resiliencia y Mejoras en el Buscador de Duplicados**:
  - Botón «Comparar» en duplicados de música: permite enfrentar auditivamente y en paralelo dos versiones o bitrates desde las tarjetas de resultados.
  - Corrección de bloqueo ante arrastre de archivos: soltar un archivo individual sobre el área de escaneo ya no congela la navegación ni bloquea las pestañas; el sistema deduce automáticamente la carpeta contenedora y restablece los estados de arrastre limpiamente.
- **Instancia Múltiple Flotante (Pin) para Imágenes y Vídeos**:
  - Desacople flotante (*Always-on-Top*): fija imágenes y vídeos en ventanas secundarias independientes para mantener referencias visuales continuas mientras trabajas en otras aplicaciones.
  - Barra de tareas despejada: las ventanas secundarias no generan botones adicionales en la barra de tareas de Windows (`skip_taskbar`), preservando un entorno limpio.
  - Navegación ininterrumpida: al desacoplar un archivo, el Explorador de Windows conserva su foco y la ventana principal de Quick Look continúa alternando medios con normalidad.
- **Blindaje de Renderizado y Recuperación en Quick Look**:
  - Aislamiento de fallos con recuperación en caliente ante imágenes corruptas o archivos bloqueados por el sistema, ofreciendo tarjeta de reintento y restablecimiento automático al cambiar de archivo.
  - Atajos de teclado para recarga rápida (`F5` y `Ctrl + R`) directamente dentro del visor.
- **Opción de Salvaguarda en la Bandeja del Sistema (System Tray)**:
  - Nueva acción «Reiniciar Prisma» en el menú contextual de la bandeja de Windows para relanzar la aplicación con un solo clic.
- **Soporte de Vídeo QuickTime `.mov` y Estabilidad**:
  - Compatibilidad ampliada con archivos `.mov` (CineForm y Apple ProRes) mediante proxies acelerados en caché temporal de alta velocidad.
  - Corrección de estabilidad al pulsar Escape dentro del reproductor principal.

## [1.1.3] - 2026-09-15

### Resumen
Presentamos **Prisma v1.1.3**, una actualización de gran refinamiento ergonómico y potencia multimedia. Esta entrega integra el **Escalado Neuronal por IA en Segundo Plano**, permitiendo procesar y super-resolver ilustraciones y fotografías mediante aceleración por GPU (Vulkan NCNN) directamente dentro de Prisma y de forma 100% silenciosa, con tiling adaptativo anti-OOM y un visualizador interactivo de comparación antes/después con pantalla dividida. Asimismo, optimiza a fondo el **Buscador y Comparador de Duplicados** implementando la comparativa cruzada estricta entre carpetas (Base vs Depurar) para garantizar la protección total de tus archivos originales con una nueva barra compacta dual, y revoluciona el **Comparador de Imágenes** con un flujo intuitivo de ranura de espera interactiva y soporte nativo de Arrastrar y Soltar (*Drag & Drop*) OLE en toda la experiencia.

### Detalles
- **Super-Resolución e Inferencia Neuronal en Segundo Plano (Prisma Upscaler Vulkan)**:
  - Motor de IA integrado directamente en el backend de Prisma (`realesrgan-ncnn-vulkan.exe`) ejecutado de forma silenciosa en segundo plano (`CREATE_NO_WINDOW`), sin abrir consolas ni ventanas externas.
  - Tiling adaptativo (64 y 32) para estabilidad garantizada contra falta de memoria VRAM tanto en GPUs dedicadas (NVIDIA RTX / AMD Radeon) como en GPUs integradas (AMD Radeon 780M / Intel Iris).
  - Redimensionamiento Lanczos3 de alta precisión para factores 2x y 3x preservando la máxima fidelidad en bordes y texturas.
  - Visualizador interactivo de super-resolución: deslizador de pantalla dividida (*Split Slider*) antes y después, cronómetro en vivo y acciones directas («Abrir Carpeta», «Volver a Escalar» y «App Desktop»).
- **Buscador de Duplicados: Comparativa Cruzada Estricta y Barra Compacta Dual**:
  - Clasificación de origen de archivos para asegurar que la comparación se efectúe exclusivamente entre la carpeta a depurar y la carpeta base protegida, eliminando por completo los falsos positivos intra-carpeta tanto en detección por hash binario exacto como en similitud perceptual visual (dHash de 64 bits) y acústica (metadatos Lofty y duración para música).
  - Barra compacta dual inteligente que reduce automáticamente la cabecera a 44 px al seleccionar ambas carpetas, liberando más de 85 px de espacio vertical para la exploración cómoda de resultados, con distintivos tonales en Material 3 Expressive (Base en esmeralda y A Depurar en naranja), intercambio instantáneo (`⇄`), rutas formateadas y soporte de arrastre de carpetas.
- **Suite de Comparación de Imágenes: Ranura de Espera, Selector Compacto y Drag & Drop Universal**:
  - Flujo de comparación deliberado: la imagen de partida se fija como referencia en la Imagen A (Base) y el Slot B inicia en espera con una tarjeta interactiva espaciosa con zona de soltado y accesos directos a «Biblioteca» y «Explorador», eliminando el auto-emparejamiento arbitrario.
  - Modal intermedio compacto al pulsar «+ Añadir foto» o «Cambiar»: despliega una ventana centrada y ligera con área receptora de soltado y botones de selección rápida sin saltar abruptamente a la lista completa de fotos.
  - Soporte nativo de Arrastrar y Soltar (*Drag & Drop*): arrastra imágenes directamente desde el Explorador de Windows sobre la ranura vacía, sobre el modal de fuentes, sobre el selector de biblioteca o sobre las mitades activas de la pantalla para reemplazar la Imagen A o B al instante.
- **Personalización y Variantes de Fondo**:
  - Nuevas variantes de color de fondo en Configuración (*Prisma*, *Neutral* y *Miku*) para personalizar la atmósfera visual de la aplicación.

## [1.1.2] - 2026-09-13

### Resumen
Presentamos **Prisma v1.1.2**, una actualización de gran envergadura que introduce el **Buscador y Comparador de Duplicados Multimodal** con soporte inteligente para Imágenes, Vídeos y Música, la nueva arquitectura de **Hero Dropzone Central con optimización vertical**, la gestión modular de **Herramientas en Configuración y Barra Lateral**, la previsualización enriquecida en **Quick Look para documentos y libros con multi-ventana desacoplada**, y la implementación del soporte nativo de **Arrastrar y Soltar OLE Win32** para carpetas y archivos en toda la suite.

### Detalles
- **Buscador y Comparador de Duplicados Multimodal (Imágenes, Vídeos y Música)**:
  - **Detección Acústica Inteligente para Música**: Incorporación de un pipeline híbrido de dos niveles: Nivel 1 mediante hash binario exacto en streaming y Nivel 2 con análisis de metadatos (Artista, Título, Álbum normalizados) y tolerancia temporal de duración.
  - **Puntuación Hi-Res de Audio**: Algoritmo inteligente que prioriza automáticamente pistas de máxima fidelidad (formatos sin pérdida como FLAC, WAV o ALAC y tasas de bits elevadas de 320 kbps) frente a versiones comprimidas, permitiendo depurar o reemplazar copias de baja calidad con un solo clic.
  - **Detección Visual y Hash para Imágenes y Vídeos**: Búsqueda por copia binaria exacta y similitud perceptual (dHash de 64 bits con tolerancia porcentual configurable), complementada con el visor de comparación frente a frente interactivo con zoom de punto focal y división en vivo.
  - **Comparativa Cruzada de 2 Carpetas (Base vs Depurar)**: Selección de carpetas independientes para proteger una carpeta base intacta y depurar o actualizar una carpeta de origen o dispositivo externo.
  - **Acciones Flexibles en Lote e Individuales**: Selección masiva por grupo tri-state, reemplazo atómico de versiones base conservando nombres naturales, traslado seguro a carpetas de respaldo o cuarentena y envío directo a la papelera del sistema.
- **Hero Dropzone Central y Máximo Aprovechamiento Vertical**:
  - Sustitución de las barras superiores estáticas por un **Hero Dropzone interactivo**: el centro de la pantalla actúa como receptor principal de arrastre y clic, abriendo el diálogo de selección de carpetas con un solo toque o recibiendo carpetas arrastradas desde el Explorador de Windows.
  - Al seleccionar una carpeta, la cabecera se transforma en una barra compacta ultra-delgada de 36 px, liberando el 100% de la altura vertical disponible para explorar cómodamente las tarjetas de duplicados sin recortes.
  - Experiencia interactiva unificada también en la cola de conversión por lotes del **Convertidor Prisma**.
- **Gestión Modular de Herramientas en Configuración y Barra Lateral**:
  - Nueva pestaña dedicada «Herramientas» en los Ajustes del Sistema para conmutar la visibilidad de cada módulo integrado (Conversor, Renombrador, Duplicados, Luna Fetch, Gallery-DL, Wallpapers Aurora).
  - Acceso directo de primer nivel a Duplicados desde la sección `HERRAMIENTAS` de la barra lateral, sincronizado entre ventanas y persistido localmente.
- **Quick Look para Documentos, PDFs, Libros y Multi-ventana Desacoplada**:
  - Previsualización rápida con dimensionamiento generoso y reactivo por porcentaje de monitor (70% de ancho y 80% de alto) para archivos Markdown, Texto plano, PDF, EPUB y archivos comprimidos (.zip).
  - Integración del botón «Editar» para invocar el editor predeterminado del sistema operativo y botón «Abrir» para transicionar fluidamente al visor completo dentro de Prisma.
  - Sanitización de rutas con caracteres especiales (como arrobas `@`) en el visor nativo y gestión desacoplada de ventanas con aislamiento de límites y cierre ágil mediante teclado o cursor.
- **Arrastrar y Soltar Nativo OLE Win32 en Todo el Ecosistema**:
  - Implementación de un receptor nativo OLE `IDropTarget` en Rust para captura de `CF_HDROP`, con re-registro dinámico al enfocar la ventana principal, garantizando el cursor de copia (+) sin bloqueos de cursor del sistema operativo.
  - Soltado directo de carpetas y archivos en el Renombrador (cargando y listando su contenido al instante), en el Convertidor (auto-detectando el tipo de medio y poblando la cola por lotes) y en el Buscador de Duplicados (asignando carpetas de búsqueda y depuración).

## [1.1.1] - 2026-09-11

### Resumen
Presentamos **Prisma v1.1.1**, una versión de estabilidad y afinamiento centrada en perfeccionar la previsualización rápida (**Quick Look**) para archivos de vídeo. Esta actualización resuelve la detección de proporciones y dimensiones nativas en Windows, elimina el parpadeo negro inicial mediante extracción nativa de póster en el primer fotograma, garantiza la reproducción inmediata de vídeos re-renderizados o sobrescritos desde herramientas de edición externa (como DaVinci Resolve) y optimiza la huella de almacenamiento en compilación.

### Detalles
- **Detección Precisa de Dimensiones en Quick Look**: Corrección en la lectura de propiedades de vídeo del sistema para garantizar el dimensionamiento exacto de la ventana sin deformaciones ni anchos desproporcionados, complementado con validación de límites de seguridad y detección secundaria automatizada.
- **Apertura Inmediata Sin Parpadeos (Póster de Fotograma)**: Incorporación de generación de póster nativo instantáneo al abrir la previsualización, permitiendo visualizar el primer cuadro del vídeo de inmediato mientras el motor multimedia se inicializa con transiciones fluidas.
- **Soporte para Vídeos Sobrescritos (DaVinci Resolve / Editores)**: Invalidación dinámica de caché en streaming local y liberación inmediata de recursos del archivo al cerrar o pausar el visor, permitiendo previsualizar al instante vídeos modificados o re-exportados con el mismo nombre sin bloqueos de archivo ni pantallas negras.
- **Tarjeta de Estado Resiliente en Quick Look**: Incorporación de un panel informativo amigable con botón de reintento y acceso directo para «Abrir en reproductor completo» ante contenidos con formatos o flujos avanzados.
- **Optimización de Almacenamiento y Compilación**: Estandarización de perfiles ligeros para dependencias nativas, recuperando espacio sustancial en disco y mejorando los tiempos de respuesta generales.

## [1.1.0] - 2026-09-10

### Resumen
Presentamos **Prisma v1.1.0**, una actualización mayor que introduce el **Convertidor Multimedia por Lotes** impulsado por el motor nativo de FFmpeg, incorpora tratamiento especializado de **Audio Lossless de Máxima Fidelidad (FLAC y WAV)**, despliega los nuevos selectores personalizados **CustomSelect (Material 3 Expressive)** en toda la suite, unifica el acceso al **Ecualizador DSP y Selector Físico de Salidas de Audio** en el reproductor de vídeo con sincronización en tiempo real, y perfecciona la ergonomía visual del visor con posicionamiento dinámico de notificaciones y optimizaciones en Quick Look.

### Detalles
- **Convertidor Multimedia por Lotes (Motor Nativo FFmpeg)**: Suite integral de conversión y procesamiento de medios en segundo plano para archivos individuales o carpetas enteras:
  - **Vídeo a Audio**: Extracción directa de bandas sonoras a MP3, FLAC, WAV, AAC, OGG y M4A con selección granular de canales de audio (estéreo o mono).
  - **Conversor de Vídeo**: Transcodificación multiformato a contenedores MP4, MKV y WebM, con soporte de aceleración y códecs modernos H.264 (máxima compatibilidad), HEVC / H.265 (alta compresión), AV1 (nueva generación ultra eficiente) y copia de stream directo sin recodificar (*stream copy*), además de reescalado opcional a 1080p, 720p o 480p preservando la relación de aspecto.
  - **Transcodificador de Audio**: Conversión entre formatos acústicos con control exhaustivo de calidad y reglas apiladas de renombrado por lote (prefijos, sufijos y sustitución inteligente de texto).
- **Tratamiento Especializado para Audio Lossless (FLAC y WAV)**: Eliminación definitiva de opciones de compresión con pérdida al procesar formatos acústicos puros. Al seleccionar FLAC, el conversor aplica compresión lossless óptima (Nivel 8 bit-perfect o Nivel 5 rápido) sin descartar información armónica; al seleccionar WAV, aplica codificación PCM sin compresión a 24 bits Hi-Res (calidad de estudio de grabación) o 16 bits (estándar CD). Los formatos comprimidos (MP3, AAC, OGG, M4A) conservan sus perfiles de tasa de bits dedicados de hasta 320 kbps.
- **Selectores Personalizados Material 3 Expressive (`CustomSelect`)**: Sustitución integral de los selectores HTML nativos del navegador por un componente atómico estilizado (`src/shared/ui/CustomSelect.tsx`). Incorpora elevación contextual sobre tarjetas circundantes (`z-index`), apertura animada con micro-transición fluida, chevron interactivo con rotación suave, marca visual de verificación (`check`) en la opción activa, descripciones complementarias, compatibilidad con temas dinámicos claro y oscuro, y control ágil mediante teclado o clic exterior.
- **Ecualizador DSP & Conmutador de Salida Físico Unificado en Vídeo**: El botón de ecualizador en el reproductor de vídeo ahora enlaza de forma directa con el modal completo del Ecualizador DSP (`DspEqualizerModal`), unificando la experiencia con el reproductor musical. Permite alternar la salida de audio activa (altavoces, auriculares, interfaces de sonido) en plena reproducción con propagación en caliente mediante `setSinkId` y el evento en tiempo real `prisma-audio-sink-change`. Se optimizó la jerarquía visual de capas (`z-index: 100010`) para sobreponer el modal nítidamente sobre el escenario de vídeo y se añadió la salida automática de pantalla completa al invocar los ajustes acústicos.
- **Perfeccionamiento Dinámico de Notificaciones y Quick Look**: El toast flotante de captura de fotogramas a resolución nativa (`.video-snapshot-toast`) ahora ajusta su elevación automáticamente a 28 px cuando los controles del reproductor se ocultan para eliminar espacios vacíos, transicionando suavemente a 136 px al detectar actividad del usuario. Adicionalmente, se optimizó el servicio de gancho de teclado en Quick Look para una intercepción limpia y reactiva de la barra espaciadora en el Explorador de Windows.

## [1.0.9] - 2026-09-04

### Resumen
Presentamos **Prisma v1.0.9**, una actualización orientada a la precisión visual y la captura de contenidos multimedia en el visor de vídeo. Esta versión introduce la **Captura de Fotogramas a Resolución Nativa** (estilo VLC Snapshot) con soporte multiformato para PNG, WebP y JPEG, la navegación cuadro a cuadro intuitiva con los nuevos atajos canónicos **F** y **Shift + F**, un panel de ajustes dedicado para definir la carpeta de guardado y formato preferido, y un sistema flotante de confirmación visual con miniatura, acceso directo en el Explorador de Windows y posicionamiento elevado sobre la barra de tiempo.

### Detalles
- **Captura de Fotogramas a Resolución Nativa (Snapshot estilo VLC)**: Extracción directa del fotograma activo con fidelidad píxel por píxel sin compresión degradante ni recortes. Permite capturar al instante pulsando el botón de obturador en la barra de control, mediante el menú de herramientas o con el atajo de teclado global `Shift + S`. Los archivos se generan automáticamente con nombres descriptivos y timestamp exacto (`Prisma_snap_[título]_[tiempo].[ext]`).
- **Navegación Cuadro a Cuadro ("F de Fotograma")**: Nueva ergonomía de control para analizar escenas con máxima precisión: pulsa `F` para avanzar exactamente 1 fotograma (+1f) y `Shift + F` para retroceder 1 fotograma (-1f). Se mantiene la compatibilidad complementaria con `E` / `Shift + E` y las teclas coma (`,`) y punto (`.`), mientras que la pantalla completa se gestiona mediante `F11`, `Alt + Enter` o doble clic.
- **Configuración de Carpeta de Destino y Formato de Assets**: Nueva sección en Ajustes > General que permite personalizar libremente el directorio donde se almacenarán las capturas (con enlace por defecto a la biblioteca de Imágenes del sistema) y seleccionar el formato de exportación preferido entre PNG (sin pérdidas), WebP (alta fidelidad compacta) o JPEG.
- **Notificación Flotante con Miniatura y Apertura en Explorador**: Cada captura despliega una notificación elegante sobre el visor con vista previa en miniatura, marca de tiempo y botón «Mostrar», que abre directamente la carpeta en el Explorador de archivos resaltando el archivo recién creado. La notificación ha sido calibrada verticalmente por encima de la barra de reproducción para garantizar un acceso libre y sin obstrucciones.

## [1.0.8] - 2026-09-03

### Resumen
Presentamos **Prisma v1.0.8**, una entrega integral que expande la experiencia acústica y visual: introduce el **Modo DSP Global de Sistema** para procesar todo el audio de Windows (YouTube, Spotify, Discord, juegos), incorpora el nuevo control de **Ganancia / Preamp Maestro** de hasta +12 dB en Efectos DSP con diseño compactado, añade el **Botón y Modal de Configuración de Reproducción** (calcado de Super Galería, con avance secuencial, repetición de cola, repetición de canción y saltos anidados), y renueva el **Sistema de Temas Dinámicos y Colores de Énfasis** con fórmula matemática de luminancia relativa que garantiza contraste accesible WCAG 2.1.

### Detalles
- **Modo DSP Global de Sistema (WASAPI Loopback Capture & Render)**: Motor nativo en Rust puro de captura y renderizado en tiempo real con latencia ultrabaja (~10 ms) y soporte de hilo crítico multimedia de Windows. Captura el flujo de audio del sistema operativo, lo procesa mediante el pipeline DSP de Prisma y lo entrega limpio a los altavoces o auriculares físicos seleccionados sin depender de aplicaciones externas.
- **Control de Ganancia / Preamp Maestro y Tarjetas Compactas**: Nuevo control deslizante de Ganancia al inicio de "Efectos DSP" con rango de -12.0 dB a +12.0 dB (casi 4x de amplificación lineal de potencia en MPV y WASAPI) con atajo de doble clic para restablecer a 0.0 dB neutro. Todas las tarjetas de efectos han sido adelgazadas y compactadas para caber cómodamente en el panel.
- **Botón y Modal de Configuración de Reproducción**: Botón interactivo en la barra de reproducción (`→` secuencial, `🔁` repetición de cola, `🔂` repetición de canción) que abre el nuevo diálogo de configuración con dos pestañas:
  - **Sencillo**: Selección rápida de avance normal, repetición de cola o repetición de pista.
  - **Avanzadas**: Comportamiento al finalizar la canción (detener, cargar pausada o reproducir) y salto automático de colas con sub-opción jerárquica de bucle anidada.
- **Sistema de Temas y Colores de Énfasis**: Soporte para seis paletas de acento (destacando Morado Prisma, junto a Rosa Aurora, Azul Eléctrico, Verde Esmeralda, Ámbar Cálido y Cyan Neón) y **Tematizador Reactivo a la Música** con fórmula matemática de luminancia relativa ($L \approx 0.179$) y ponderación de saturación ($\text{sat}^{2.2}$) que garantiza legibilidad y contraste AAA incluso con carátulas luminosas o desaturadas.
- **Rediseño Equilibrado en Configuración**: Reorganización de "General y Sistema" en columnas balanceadas sin espacios vacíos, cuadrícula simétrica 3x2 para colores de énfasis y separación modular del panel de barra de progreso.
- **Ruteo de Salida Universal y Soporte para MIXLINE**: El selector de dispositivos de salida en el ecualizador lista todos los endpoints de audio activos de Windows, permitiendo redirigir el sonido procesado a interfaces de streaming como `MIXLINE`, altavoces, monitores o auriculares, excluyendo únicamente el canal de captura de Prisma para prevenir bucles de retroalimentación.
- **Continuidad Acústica Sin Pausas entre Pestañas**: Arquitectura persistente de audio con sincronización en caliente en memoria (`matches_devices`). Al alternar entre Inicio, Escuchar, Ecualizador, Música y Vídeos, el motor no recrea los hilos ni reinicia el flujo de audio, garantizando reproducción continua sin micro-cortes.
- **DSP en Reproductor de Vídeo y Modo PiP (Web Audio API)**: Cadena Web Audio de 10 bandas y procesadores acústicos conectada directamente al elemento de vídeo HTML5, conservando ecualización y refuerzo dinámico incluso al proyectar en ventana flotante Picture-in-Picture.
- **Graves Compactos y Centrados (Dual-Mono HyperBass)**: Reordenamiento y calibración matemática del filtro de sub-bajos a 90 Hz ($Q = 2.5$) y 55 Hz ($Q = 2.2$) colocado tras el procesamiento de ensanchamiento estéreo. Elimina la dispersión o fuga hacia los laterales, logrando un golpe de graves sólido, seco y contundente en el centro.
- **Descargador de Letras Sincronizadas (.lrc para Karaoke)**: Herramienta inteligente de búsqueda y descarga masiva por lotes para carpetas y álbumes completos (LRCLIB). Limpia títulos automáticamente, omite pistas con letras preexistentes y guarda archivos `.lrc` compañeros en UTF-8 listos para karaoke en Prisma y reproductores externos.
- **Identidad Oficial del Ecosistema**: Actualización oficial del lema a *«Prisma · Tu espacio de multimedia»* e integración en Windows bajo la denominación *«Prisma Audio Enhancer (Prisma Audio Engine)»*.

## [1.0.7] - 2026-09-03
 
### Resumen
Llega **Prisma v1.0.7**, una de las mayores actualizaciones del producto, encabezada por la nueva **Suite de Ecualización y Procesamiento DSP de Audio de Alta Fidelidad** con tecnología de refuerzo acústico sin distorsión (inspirada en la arquitectura de FxSound), **micro-interacciones fluidas y reproducción sin interrupciones** en toda la biblioteca de música y vídeo, el **Renombrador Masivo Multimedia** con reglas apiladas e intuitivas, la sincronización profunda con el ecosistema **Aurora Synapse** (handoff, control remoto y enrutamiento inteligente), el nuevo motor nativo de conversión de imágenes ultrarrápido en Rust, y la estandarización global de scripts y comandos de desarrollo.

### Detalles
- **Suite de Ecualización Gráfica y Procesamiento DSP de Audio**: Ecualizador de 10 bandas de alta precisión con curva spline interactiva y 5 procesadores de señal en tiempo real: Claridad armónica (*Aural Exciter*), pegada de graves (*HyperBass*), expansión estéreo 3D (*Wide Mid-Side*), ambiente acústico y refuerzo dinámico (*Dynamic Boost*). Incluye selector instantáneo de dispositivos de salida de audio y acceso directo desde el reproductor y la bandeja del sistema (*System Tray*).
- **Refuerzo Dinámico Limpio sin Distorsión (Arquitectura FxSound)**: Implementación de una etapa de compresión ascendente de codo ancho (*soft-knee RMS*) y limitador predictivo *lookahead* a -0.17 dBFS (con ventana de 7 ms). Aumenta la sonoridad percibida y el impacto acústico de la música y vídeos sin sobrecargar la señal, eliminando completamente el *clipping* digital y la distorsión a volumen alto.
- **Experiencia de Reproducción Unificada y Micro-animaciones**: Botón flotante circular rosa de aparición suave exclusivamente en hover sobre las carátulas de música y miniaturas de vídeo. Incorpora micro-animación elástica de pulsación (*pop bounce*) y onda expansiva luminosa (*ripple ring*) al reproducir. La reproducción de pistas, álbumes y carpetas inicia en segundo plano sin expulsar al usuario al panel "Escuchar", permitiendo navegar libremente mientras suena la música.
- **Renombrador Masivo con Reglas Apiladas e Intuitivas**: Nueva distribución visual basada en una línea por componente ("un elemento por línea"), brindando espacio completo a selectores y contadores de caracteres sin recortes. Incorpora menús desplegables de ancho completo con alineación milimétrica y panel de plantillas rápidas combinadas con insignias de conteo de pasos.
- **Sincronización Avanzada con Aurora Synapse**: Soporte integral para deep links y URIs canónicas en Windows, receptor de continuidad de reproducción (Handoff) desde dispositivos móviles, servidor local HTTP de alta velocidad para carátulas, letras sincronizadas y telemetría, y emisión automática de beacons UDP para descubrimiento en red local.
- **Motor de Conversión de Imágenes Nativo**: Conversión y redimensionado de imágenes de alto rendimiento procesado directamente en memoria en Rust (`Lanczos3`) para formatos WebP, PNG y JPG, eliminando incompatibilidades de códecs y reduciendo drásticamente los tiempos de procesamiento.
- **Iconografía Oficial y Estandarización de Scripts**: Actualización integral de los identificadores visuales del ecosistema y adopción del estándar global de comandos en `package.json` (`build:web`, `build:desktop`, `compile`, `release`) para una experiencia de desarrollo homogénea.

## [1.0.6] - 2026-08-29

### Resumen
Actualización **Prisma v1.0.6** centrada en la evolución mayor de **Prisma Quick Look** hacia una experiencia de exploración continua y multiformato sin robar foco en Windows, la integración de un **Inspector EXIF** nativo de alta velocidad, soporte para previsualizar **libros electrónicos EPUB** y **archivos comprimidos ZIP/RAR**, la incorporación del **Panel Lateral de Información Técnica en el visor de fotos** (`I`), y la optimización en la alternancia y renderizado de colas de reproducción musical.

### Detalles
- **Navegación Continua con Flechas en Quick Look**: Al pulsar la barra espaciadora (`Espacio`) sobre cualquier archivo en el Explorador de Windows o Escritorio, la vista previa se abre sin arrebatar el foco activo. El usuario puede utilizar las teclas de dirección (`←`, `→`, `↑`, `↓`), `Inicio`, `Fin`, `RePág` y `AvPág` para desplazarse libremente entre archivos de cualquier tipo con ajuste dinámico de tamaño sin parpadeos.
- **Soporte de Archivos Comprimidos (.zip, .7z, .rar)**: Vista previa estructurada con desglose de carpetas y archivos internos, buscador reactivo en tiempo real y estadísticas de tamaño comprimido vs descomprimido.
- **Libros Electrónicos (.epub)**: Portada tridimensional en alta definición, sinopsis, metadatos editoriales y navegador interactivo de capítulos.
- **Inspector EXIF Nativo (Quick Look y Visor Principal)**: Motor de extracción fotográfica ultrarrápido en Rust puro sin dependencias externas. Detecta cámara, lente, apertura, obturador, ISO, distancia focal, balance de blancos, modo de medición, flash y coordenadas GPS con enlace directo a mapas.
- **Panel Lateral de Información en Visor de Fotos (`I`)**: Ficha técnica completa accesible desde el menú Herramientas o con la tecla `I`, mostrando resolución, relación de aspecto, megapíxeles, parámetros de exposición y botones rápidos para copiar ruta o abrir carpeta en Windows.
- **Gestión de Colas Musicales sin Cortes ("Escuchar")**: Interacción inmediata en las pestañas de colas de reproducción simultáneas y visualización completa y fluida de listas de más de 200 canciones sin recortes artificiales.
- **Cabecera Minimalista y Maximización Lógica**: Diseño de cabecera con botonera de sólo iconos para dar espacio completo al nombre del archivo, maximización adaptativa al área de trabajo del monitor y normalización integral de rutas de Windows.

## [1.0.5] - 2026-08-24

### Resumen
Actualización **Prisma v1.0.5** enfocada en la ergonomía y limpieza visual del visor multimedia, la reorganización modular de herramientas en menús desplegables para imágenes y vídeos, ampliación extrema del rango de zoom desde el 5%, perfeccionamiento del modo de alternancia A/B en la comparativa de fotos, integración nativa precisa con el Explorador de Windows y multiventana desacoplada, junto con la renovación del icono de alto contraste con fondo blanco sincronizado en todos sus puntos de consumo.

### Detalles
- **Menús desplegables de Herramientas**: Reorganización limpia de las cabeceras en el visor de imágenes y en el reproductor de vídeo mediante menús desplegables modulares con estética de cristal. Agrupan de forma ordenada Edición (`E`), Convertidor, Comparativa (`C`), Renombrado (`F2`), Multiventana, Mostrar en explorador, Enviar a Móvil y Presentación (`Espacio`), retirando botones redundantes de las barras principales.
- **Persistencia inteligente de controles**: Los paneles, cabeceras y barras de transporte se mantienen visibles e interactivos de forma continua mientras el puntero se encuentre sobre ellos o cuando el menú de herramientas esté abierto, evitando desapariciones o auto-ocultamientos involuntarios.
- **Rango de zoom ultra amplio en imágenes**: Extensión del límite mínimo de zoom hasta el **5% (0.05)** con pasos dinámicos de aumento y desplazamiento fluido (`pan`) con el cursor para inspeccionar ilustraciones y fotos de ultra alta resolución.
- **Suite de Comparativa refinada (Modo Alternar A/B)**: El indicador de foto, título y dimensiones en píxeles se eleva de forma compacta a la parte superior, unificando la altura, encuadre vertical y escala visual para que sea idéntica y consistente con los modos Cuadrícula y Lado a lado.
- **Integración con el Explorador de Windows y Multiventana**: Corrección en el comando nativo de apertura de archivos (`/select`) para resaltar el elemento seleccionado en el Explorador de Windows y normalización integral de rutas para abrir previsualizaciones flotantes independientes a la par sin fricción.
- **Identidad de alto contraste en Windows**: El nuevo icono con base blanca mantiene el símbolo de Prisma nítido y reconocible en tamaños pequeños (barra de tareas, bandeja del sistema, ejecutable e instalador), sincronizado automáticamente antes de cada compilación.

## [1.0.4] - 2026-08-22

### Resumen
Actualización **Prisma v1.0.4** centrada en una carga inicial más estable, el refinamiento visual de Inicio, Wallpapers y Música, y una integración más segura con el catálogo de **Wallpapers Aurora**. La interfaz conserva el lugar de cada sección mientras se hidratan las bibliotecas, reduce el trabajo simultáneo y mejora la coherencia de estados interactivos en los temas Claro y Oscuro.

### Detalles
- **Inicio más estable y carga escalonada**: Los estantes de Música, Vídeos e Imágenes mantienen su posición durante la carga mediante espacios reservados coherentes. Los escaneos iniciales se coordinan de forma secuencial y las vistas previas visuales aplican límites por cantidad y memoria estimada para reducir saltos, bloqueos y presión innecesaria sobre equipos con recursos limitados.
- **Wallpapers Aurora adaptables y protegidos**: El catálogo utiliza la API web versionada de Aurora, admite autenticación opcional y se degrada de forma controlada al catálogo público. La búsqueda incorpora espera breve y cancelación de solicitudes anteriores; las categorías se construyen con los datos disponibles y las acciones HD permanecen deshabilitadas cuando Aurora marca un recurso como no autorizado o no entrega su URL protegida.
- **Visor de wallpapers sin bandas residuales**: El modal adapta su ancho a la proporción natural de cada imagen, evitando espacios internos laterales o superiores y manteniendo visibles las acciones principales. También se refinó la altura de los controles para conservar la armonía del encabezado y del visor en distintos tamaños de ventana.
- **Títulos musicales y colas consistentes**: Prisma respeta el título y el artista incrustados en los archivos antes de interpretar el nombre del archivo. Las colas guardadas se reconcilian con los metadatos actuales sin perder su orden, muestran una carátula de respaldo cuando falta la original, recuperan el redondeo completo al final del panel y permiten arrastrar horizontalmente la franja de colas cuando existen más elementos.
- **Interacciones visuales unificadas**: Navegación, colecciones, Inicio y Wallpapers comparten estados de hover y foco más consistentes en modo Claro y Oscuro, con tokens semánticos y reducción de movimiento cuando el sistema lo solicita.

## [1.0.3] - 2026-08-20

### Resumen
Actualización **Prisma v1.0.3** enfocada en el perfeccionamiento visual y ergonómico del catálogo de **Wallpapers Aurora** con tarjetas limpias y títulos animados en hover, visor maximizado al 80% de ancho y 90% de alto, optimización de micro-interacciones elásticas en controles de transporte bajo Material 3 Expressive, corrección integral de contraste e inversión cromática de textos en botones para temas Claro y Oscuro, transiciones asíncronas de vídeo sin pausas ni desaparición abrupta del cursor, simplificación del visor de letras y sincronización centralizada de versión en toda la interfaz.

### Detalles
- **Galería Bento y Visor Cinematográfico de Wallpapers**: Las tarjetas de fondos de pantalla ahora presentan el arte de forma completamente limpia en reposo, desplegando los títulos, resolución, categoría y favoritos únicamente al interactuar con el puntero en hover. El modal y visor de wallpapers aprovecha hasta el 80% de ancho y 90% de alto de la pantalla, maximizando la imagen con ajuste inteligente sin espacios negros residuales.
- **Micro-interacciones y Corrección de Contraste en Botones**: Incorporación de físicas elásticas de resorte en controles secundarios y transporte de audio/vídeo. Refactorización completa de todos los botones de acción (`filled`, `tonal` y variantes primarias) con tokens semánticos de diseño, garantizando legibilidad y contraste del 100% de textos e iconos tanto en reposo como en hover y pulsación en temas Claro y Oscuro.
- **Transición Asíncrona y Puntero Continuo en Vídeo**: Ejecución asíncrona en segundo plano para la lectura de pistas de audio, subtítulos y metadatos nativos, erradicando micro-bloqueos en el hilo de la interfaz al cambiar de vídeo o pista. El cursor del ratón y los controles permanecen activos y visibles de forma natural durante la navegación interactiva.
- **Simplificación del Visor de Letras y Cabeceras**: Rediseño enfocado del visor de letras eliminando acciones redundantes para priorizar la experiencia inmersiva de pantalla completa y edición rápida, junto con la unificación de acciones en cabeceras de colecciones bajo el comando integral de administración de fuentes.
- **Centralización de Recursos y Sincronización de Versión**: Estandarización de los iconos oficiales de alta resolución de las aplicaciones vinculadas (*Luna Fetch, Gallery-DL GUI, Super Gallery, LyraFlow y Ely-Tesia*) servidos directamente desde el repositorio central, junto con un módulo único de sincronización de versión para la barra lateral y el diálogo informativo de Acerca de.
- **Control de Zoom y Salida Universal con Escape en Imágenes**: Garantía de salida inmediata del visor de imágenes con la tecla `Escape` independientemente del nivel de aumento (>100%), además del atajo `R` para restablecer al instante la escala nativa del archivo visual.

## [1.0.2] - 2026-08-20

### Resumen
Actualización **Prisma v1.0.2** enfocada en la nueva **Suite de Comparativa de Imágenes Multimodal** integrada al visor y a QuickLook, compatibilidad con instancias y ventanas desacopladas en paralelo, modo desarrollo aislado con bypass de bloqueo, rediseño adaptable de fondos de pantalla en **Bento Grid** denso de 12 columnas, expansión de la **Suite Musical Online** (Música, Instrumentales y Karaokes) con prueba de servidor en vivo y estabilización de alto rendimiento en las barras de progreso sin layout thrashing.

### Detalles
- **Suite de Comparativa de Imágenes Multimodal**: Nueva herramienta de comparación visual accesible directamente desde el visor de fotos (botón dedicado o atajo `C`) y desde la previsualización de QuickLook. Incorpora selector modal de archivos con búsqueda en tiempo real y 4 modos de inspección: Cortina Deslizante (*Split Slider* con tirador interactivo), Lado a Lado simétrico, Alternancia Rápida (*Flicker* A/B para detección de microdiferencias a 60 Hz) y Mapa de Diferencia/Relieve matemático con zoom sincronizado hasta 500%.
- **Ventanas Desacopladas de Quick Look y Concurrencia**: Capacidad de desacoplar múltiples previsualizaciones en ventanas independientes para comparar imágenes, vídeos o documentos en paralelo sin interrumpir el flujo principal de exploración, junto con comandos de cierre seguro de ventana nativos.
- **Modo Desarrollo Aislado y Concurrencia de Instancias**: Soporte para ejecución concurrente en entornos de desarrollo sin conflicto con la versión estable instalada mediante perfiles de almacenamiento aislados y bypass dinámico del bloqueo de instancia única.
- **Bento Grid Adaptativo para Wallpapers Aurora**: Reestructuración completa de la galería de fondos de pantalla hacia una cuadrícula Bento de 12 columnas densa sin espacios vacíos residuales, empaquetado inteligente por proporciones (16:9, 21:9, 9:16 y 1:1), tarjetas con desenfoque de cristal y botón flotante de favoritos.
- **Suite de Servicios Online y Música Aurora Cloud**: Rediseño ergonómico de la pestaña de Aurora en Configuración con panel de test de conexión en vivo (medición de latencia y ping), chips de acceso rápido e integración de la Suite Musical en 3 áreas especializadas: Explorar Música (Audio HD), Pistas Instrumentales (Off-Vocal) y Karaokes con letras dinámicas (LRC / Sing), además de interruptor granular para el catálogo de Wallpapers.
- **Autorun Persistente Tras Actualización**: Mecanismo de auto-sanado que detecta al inicio si la preferencia de inicio automático con Windows estaba activa pero el instalador limpió la entrada del registro durante la actualización, y la re-registra de forma completamente silenciosa y automática.
- **Estabilización de Barras de Progreso y Rendimiento**: Migración del motor de canvas en `MediaProgressBar` hacia `ResizeObserver`, erradicando el cálculo continuo de layout por cuadro, asegurando un área de interacción inmutable de 28px y eliminando por completo cualquier parpadeo u oscilación de altura al interactuar con el puntero en vídeos y música.

## [1.0.1] - 2026-08-17

### Resumen
Actualización **Prisma v1.0.1** orientada a la expansión del ecosistema con hubs dedicados para **Luna Fetch** y **Gallery-DL GUI** en la barra de herramientas, sinergia activa con **Super Gallery** y panel enriquecido de aplicaciones vinculadas en **Aurora Synapse**, el nuevo **Convertidor Prisma** por lotes con soporte de carpetas completas y menús contextuales, agrupación inteligente de música por metadatos de álbum con vista de detalle dedicada, aislamiento selectivo de carpetas ocultas únicamente en la línea de tiempo, miniaturas completas en la vista de árbol y perfeccionamiento de alta precisión en **Prisma Quick Look** para Windows 11 con pestañas.

### Detalles
- **Herramientas del Ecosistema (Luna Fetch & Gallery-DL GUI)**: Secciones dedicadas en la barra de herramientas para Luna Fetch (descarga de vídeos y audio con selectores interactivos de formato y calidad) y Gallery-DL GUI (descarga masiva de álbumes, perfiles de arte y galerías completas con 4 modos de estructura), con comunicación directa por socket local / IPC, apertura fluida de contenidos en Prisma y diseño 100% armonizado bajo la paleta Material 3 Expressive.
- **Panel de Sinergia y Apps Vinculadas en Aurora Synapse**: Panel renovado en Configuración con detección de presencia LAN, gestión de carpeta de guardado y catálogo de aplicaciones vinculadas (Luna Fetch, Gallery-DL GUI, Super Gallery, LyraFlow, Ely-Tesia) con iconos oficiales empaquetados en alta resolución, badges de estado (*«Sinergia Activa»* / *«Próximamente»*) y botones de apertura directa o enlace a descargas y repositorios.
- **Convertidor Prisma e Integración Contextual**: Módulo de conversión por lotes para imágenes con soporte de procesamiento de archivos sueltos o carpetas completas, ajustes de redimensión proporcional, calidad y formatos (JPG, PNG, WebP, AVIF, BMP, TIFF, GIF...). Incluye acción directa desde el menú contextual con clic derecho en carpetas, álbumes y nodos del árbol jerárquico para enviar lotes al instante.
- **Carpetas Ocultas con Aislamiento Selectivo para la Línea de Tiempo**: Las carpetas configuradas como ocultas ahora se filtran exclusivamente en la pestaña de Tiempo, manteniéndose completamente visibles, indexadas y navegables en las vistas de Carpetas y Árbol Jerárquico.
- **Visualización Íntegra y Menús Contextuales en el Árbol**: Ajuste de proporción adaptativo en las miniaturas de imágenes y vídeos dentro de la vista de Árbol, evitando recortes para mostrar la composición original de cada archivo. Incorpora menú contextual (anticlic) completo en carpetas para conversión por lotes, reproducción, encolado y exploración directa.
- **Música Inteligente por Álbum y Vista Detallada**: Agrupación automática basada en etiquetas ID3 de álbum con fallback ordenado por carpetas. Nueva vista detallada de álbum con lista de pistas, duración total, carátula y doble interacción en tarjetas (clic para explorar canciones, botón central para reproducción directa), además de estabilización en el editor de metadatos.
- **Prisma Quick Look Perfeccionado para Windows 11**: Detección jerárquica de la pestaña activa en el Explorador de Windows 11 mediante seguimiento de foco e inspección de ventanas en primer plano, eliminando parpadeos y asegurando la previsualización del archivo exacto. Incorpora auto-cierre inmediato de la ventana flotante al abrir archivos con la aplicación predeterminada del sistema.
- **Densidad de Interfaz y Ajustes de Scroll**: Selector de densidad de altura en configuración con opción intermedia a 42px, inicio predeterminado en la parte superior sin retención de scroll al navegar por configuración y refactorización integral con tokens semánticos en diálogos de renombrado, convertidor y editor de etiquetas para legibilidad óptima en temas Claro y Oscuro.

## [1.0.0] - 2026-08-16

### Resumen
Lanzamiento inaugural de **Prisma v1.0.0**, la estación multimedia local-first diseñada bajo el lenguaje Material 3 Expressive para Windows. Combina reproducción de audio de alta fidelidad, visor cinematográfico de imágenes con editor integrado, reproductor de vídeo con PiP, Quick Look universal para todo tipo de archivos, **Bibliotecas Modulares Personalizables** con lector y editor in-app, y control remoto LAN mediante Aurora Synapse.

### Detalles
- **Bibliotecas Modulares y Lector/Editor Integrado**: Creación y gestión de colecciones personalizadas (Libros/PDFs, Documentos Markdown, Código Fuente, Proyectos Gráficos como Krita `.kra` y Photoshop `.psd`) con modo dividido (*Split View*), edición en tiempo real, atajos (`Ctrl+S`), control tipográfico (*Sans*, *Serif*, *Mono*) y zoom fluido de 11px a 32px.
- **Explorador y Biblioteca Universal**: Navegación fluida por Línea de Tiempo, Álbumes por Carpetas y Árbol Jerárquico para Música, Imágenes y Vídeos con ordenación dinámica por fecha, nombre, tamaño y modo aleatorio.
- **Prisma Quick Look Universal**: Previsualización instantánea con barra espaciadora desde el Explorador de Windows o Escritorio para audio, vídeo, imágenes, documentos PDF, textos planos, código y proyectos de diseño.
- **Reproductor de Vídeo y Modo PiP Adaptativo**: Proyección fluida con selección de pistas de audio y subtítulos, conmutación fluida, avance rápido 3.0x continuo y ventana flotante Picture-in-Picture que respeta la relación de aspecto original.
- **Visor y Editor de Imágenes**: Navegación suave entre fotos con zoom hasta 500%, filtros tonales, recorte interactivo, guardado seguro y aislamiento estricto de carpetas excluidas.
- **Sincronización y Mando Remoto LAN**: Control de reproducción, volumen, pistas y navegación a distancia desde dispositivos de la red local mediante el protocolo Aurora Synapse.
- **Listas de Reproducción y Gestión de Archivos**: Soporte universal de listas en formatos M3U, M3U8, PLS y XSPF con reconexión inteligente, historial consolidado y gestión de favoritos.

# 🎯 Prisma — Roadmap

Plan de trabajo, objetivos de producto y hoja de ruta estratégica del proyecto.

> **Regla del roadmap:** El Roadmap reúne los pendientes, prioridades, pausas y logros del producto. La ejecución detallada se registra dentro de `process/active/YYYY-MM-DD_objetivo/`. Cuando un proceso queda aprobado, el elemento correspondiente pasa a **Completado** (`- [x] **vX.X.X**`).

---

## 🔴 Pendientes activos

- [ ] **Fondos vivos — pausa automática con aplicaciones y juegos**: implementación local en `preview` del 2026-11-09. Se pausa vídeo, temporizador de imágenes y composición cuando la ventana activa está maximizada o cubre el monitor, incluida pantalla completa sin bordes. Se reanuda al restaurar/minimizar o volver al escritorio, conservando la pausa manual. Compilación Rust correcta y prueba aislada de geometría de pantalla completa superada; pendiente aceptación física con aplicaciones y juegos. Fundido de reanudación aplazado para priorizar la función.

- [ ] **Quick Look — HTML completo sin recorte a 32 KB**: El visor instalado trunca los documentos HTML y puede cortar sus scripts de inicialización, dejando la vista previa sin contenido dinámico. Caso observado el 2026-11-04: `12. Releases/index.html` mostraba la tabla vacía y contadores a cero. Existe una corrección local en `src-tauri/src/features/quick_look/html_document.rs` y `model.rs` para leer el HTML completo, con pruebas de regresión añadidas para scripts posteriores a 32 KB y texto UTF-8; pendiente ejecutar y verificar esas pruebas, compilar y validar en Prisma un HTML sin compactar de más de 32 KB, incluidos sus filtros y recursos relativos, y entregar la corrección en una actualización. La compactación del HTML de Releases es una solución temporal; no corrige el visor instalado.

- [ ] **Quick Look — hover de la barra superior y tooltip de maximizar**: Ajuste local del 2026-11-13: la cabecera deja de usar una región nativa de arrastre y conserva el arrastre explícito al pulsar, para permitir mostrar las acciones secundarias al pasar el cursor. El tooltip global calcula su ancho por contenido para evitar que «Maximizar» se parta junto al borde derecho. Build web y cuatro pruebas de tooltips correctos; hover sin clic y etiqueta en una línea comprobados en Chromium a 440, 310 y 220 px. Pendiente comprobar hover, arrastre y maximizar/restaurar en la ventana nativa de Windows y entregar en una actualización.

- [ ] **Estándar de Autenticación y Servicios Conectados**: callbacks PKCE corregidos para `prisma://auth/callback` y `prisma-dev://auth/callback`, adaptador Supabase y componente reutilizable en Core. Compilación y pruebas técnicas aprobadas; pendientes login real en ambas ediciones y respaldo Device Code. Modelo de 2 servicios: letras (anónimo sin login; con autoría y seguimiento logueado) y Aurora Wallpapers (público sin login; desbloqueo de versiones VIP, +18 según reglas y subida comunitaria logueado). [Proceso](process/active/2026-11-01_estandar-autenticacion-servicios/PLAN.md).

- [ ] **Fondos vivos — vídeos y capas Aurora**: catálogo de 25 efectos, galería, controles por efecto, ambiente independiente como capa 2, dinámicos, escenarios, partículas 3D/2D y parallax opcional. Coexistencia con imagen/vídeo y pausas comprobadas en WebView2; capturas PNG 1080p reutilizables. Pendientes ecualizador real, políticas automáticas, recuperación de Explorer, aceptación física final y rendimiento. [Proceso](process/active/2026-10-25_motor_wallpapers_nativo/PLAN.md).

- [ ] **Capturadora compacta y movimiento Synapse**: selector por iconos de imagen/vídeo, recortes en una pill desplegable y cuentagotas; cierre de captura antes de limpiar el lienzo y transiciones nativas desactivadas. Synapse incorpora apertura continua, entrada escalonada y señal al guardar. Control de grabación movible centrado abajo, con iconos; carpetas predeterminadas Prisma en Imágenes/Vídeos y tres rutas independientes. Build y pruebas correctos; grabación real 1080p con audio y controles verificada en Windows tras corregir tamaño de ventana y bloqueo por silencio. Pendientes el zoom intermitente, arrastre y exclusión visual de la barra. [Proceso](process/active/2026-10-25_capturadora_y_movimiento_synapse/PLAN.md).

- [ ] **Animación de transferencia Synapse al teléfono**: Implementación local del 2026-11-09: el panel superior reutiliza la barra de progreso seleccionada en Ajustes, sin interacción de búsqueda, con porcentaje real y estado final al 100%. Compilación web correcta y comprobación en Chromium con eventos de transferencia simulados (42% → 100% y cierre). Pendiente validar el envío real al teléfono en la ventana nativa.

- [ ] **Barra de progreso — Estela Cósmica y Láser**: Correcciones locales del 2026-11-09: Quick Look utiliza los colores resueltos del tema para evitar que el degradado de Cósmica reciba variables CSS sin resolver; Láser reserva el mango como decoración y muestra el haz desde el primer avance. Compilación web correcta; 16 estilos dibujados sin errores en Chromium, Cósmica animada y haz rojo comprobado al segundo 1 de una pista de 4:56. Pendiente aceptación visual en Quick Look nativo.

- [ ] **Renombrado sin sobrescrituras y tandas acumulables**: Numeración que salta nombres ocupados, movimientos protegidos, deshacer que conserva el historial ante conflictos y Shift + arrastrar para añadir tandas sin duplicados. Implementación local; pendiente de validación funcional en la aplicación con este ajuste. [Proceso](process/active/2026-10-23_renombrado_sin_sobrescrituras/PLAN.md).

- [ ] **Capturador de Pantalla — Extractor de Texto (OCR)**: Reconocimiento óptico de caracteres directamente sobre la captura de pantalla en memoria para copiar texto al portapapeles con un solo clic.

- [ ] **Grabadora de Vídeo de Pantalla**: Grabación fluida y ligera de pantalla completa o ventana seleccionada a formato MP4/WebM con controles flotantes de inicio/parada y guardado directo en la carpeta de capturas.

- [ ] **Flyout & Mini Widget de Escritorio para Medios y Volumen**: Overlay nativo y autónomo de escritorio en Tauri v2 sin dependencias externas (como FluentFlyout), con tarjeta de reproducción multimedia (carátulas HD, fotogramas de vídeo, metadata y transporte), cápsula de volumen interactiva, posicionamiento paramétrico en 6 zonas de pantalla respetando el área de trabajo de Windows, visualizador de audio reactivo integrado y modo anclado (Pin) para operar como widget de escritorio continuo.
- [ ] **Miniaturas al arrastrar archivos fuera de Prisma**: Mostrar portada, miniatura o fotograma en el cursor de arrastre para imágenes, música y vídeos; queda pendiente la revisión visual y la entrega real en Windows.
- [ ] **Inicio con archivos recientes y editor de imagen estable**: Implementados estantes por fecha de creación o modificación, arrastre nativo desde Inicio, vista previa de recorte con Enter, pincel directo, marca de agua desplazable, selector PNG/JPEG/WebP al guardar una copia y ocultación de avisos de audio en el visor de fotos. Pendiente prueba manual del arrastre hacia otra aplicación y del flujo completo de edición/guardado en Prisma de desarrollo.
- [X] **Salidas de Audio Múltiples Simultáneas (Multi-Device Audio Routing / Output)**: Enrutamiento simultáneo de la señal de reproducción hacia dos o más dispositivos de audio físicos o inalámbricos (altavoces principales, auriculares, altavoces Bluetooth, interfaces USB) al estilo Virtual DJ, con selector múltiple en el Ecualizador / DSP, volumen independiente, retardo manual por salida en pasos de 10 ms, atajo local `Ctrl+Mayús+O` y segundo atajo global `Ctrl+Mayús+Alt+P`. La calibración automática de latencia queda como mejora posterior, sujeta a medición fiable por dispositivo.
- [x] **Arrastre Nativo Universal hacia Apps Externas (Drag & Drop OS: DaVinci, Affinity, Krita, etc.)**: Soporte nativo del sistema operativo para mantener pulsado y arrastrar cualquier archivo (vídeos, fotos, música, documentos PDF, etc.) desde las cuadrículas o visores de Prisma directamente hacia aplicaciones externas como Affinity (Photo, Designer, Publisher), Krita, DaVinci Resolve, Photoshop o el Explorador de Windows mediante OLE `CF_HDROP`.
- [x] **Marca de Agua Visual y Metadatos de Autoría (Individual y por Lotes)**: Estampado paramétrico de marca de agua (logo PNG y texto con fecha/autor, escala, opacidad y anclaje adaptativo a esquinas, bordes o centro, basado en el estándar de Super Galería) en el Editor de Imágenes y en el Convertidor Prisma, junto con inyección de metadatos de derechos y autoría.
- [x] **Normalización de Volumen y ReplayGain Conmutable en DSP**: Nivelación acústica automática en el pipeline WASAPI con botón de encendido/apagado en el Ecualizador y atajo de teclado dedicado.
- [x] **Metadatos Técnicos y Marcado de Tomas de Vídeo (Workflow DaVinci)**: Ficha técnica de cámara, códec, fps y perfil de color en el reproductor de vídeo, con marcadores rápidos de toma (*Good Take*, *Descarte*, *B-Roll*, colores de clip) para pre-clasificación de material.

---

## 🟡 Intermedio (Prioridad Media/Baja)

- [ ] **Investigar y analizar el peso de la compilación y del instalador**: Medir el aporte del ejecutable, recursos y dependencias, especialmente FFmpeg, FFprobe y libmpv; revisar componentes duplicados, opciones de compilación, bibliotecas compartidas y alternativas. Comparar ahorro de tamaño, compatibilidad de formatos, mantenimiento y funcionamiento antes de proponer cambios. Pendiente de investigación, sin implementación ni fecha comprometida.

Ideas de evolución registradas el 1 de octubre de 2026 para el uso personal de Biglex. Se evaluarán según necesidades reales; no tienen fecha comprometida ni carácter urgente.

- [ ] **Conversión de Imágenes a PDF y de PDF a Imágenes**: Crear un PDF a partir de una o varias imágenes con orden de páginas configurable; exportar todas las páginas o una selección de un PDF como imágenes, con formato y resolución de salida ajustables.
- [ ] **Colecciones por Proyecto**: Reunir vídeos, imágenes, música y referencias de un trabajo mediante vínculos a sus archivos originales, sin moverlos. Añadir notas y estados como «Seleccionado», «Revisar» o «Listo».
- [ ] **Búsqueda y Filtros Ampliados**: Complementar la búsqueda existente con etiquetas y datos técnicos como cámara, resolución, fps, códec, duración y fecha. Permitir guardar búsquedas como colecciones que se actualicen según esos criterios.
- [ ] **Comparación de Resultados del Conversor**: Revisar original y resultado lado a lado; para vídeo, sincronizar el instante de reproducción. Mostrar diferencias de tamaño de archivo, resolución y parámetros de salida para valorar el resultado.
- [ ] **Preparación de Material para DaVinci Resolve**: Ampliar el marcado de tomas existente con selección de fragmentos, notas y preparación de material para edición; contemplar proxies vinculados a los originales y exportación de la selección con sus referencias.
- [ ] **Vista de Color para Cámaras**: Aplicar una LUT de previsualización y alternar original/transformado sin modificar el archivo. Evaluar después perfiles de cámara y exportación con transformación de color, validando el espacio de entrada y salida.
- [ ] **Presets Opcionales del Conversor**: Considerar ajustes guardados por Biglex para tareas recurrentes y, si llega a existir demanda de otros usuarios, perfiles prácticos de edición o envío. Idea de menor interés actual; conservar el acceso a los controles manuales.

- [ ] **Atajos de teclado configurables**: Personalización interactiva de atajos de teclado desde la vista de Configuración.
---

## ⚪ Descartado / En Pausa

- ⏸️ **Cortador de Audio Básico** — Recorte no-destructivo de segmentos de audio con vista de forma de onda, puntos de entrada/salida y exportación del fragmento. Aplazado: alta complejidad, baja urgencia actual.
- ⏸️ Integración con servicios de streaming en la nube (Prisma se mantiene como visor 100% local-first).
- ⏸️ **Refactorización y Modularización de Galería Visual (`VisualLibrary.tsx`)**: Extracción de sub-componentes de la vista principal (1,230 líneas: filtros, barra de acciones y modales de soporte) para reingresar al umbral preferido (< 900 líneas) estipulado en la arquitectura del proyecto.

---

## 🟢 Completado

- [x] **v2.0.4 — 2026-12-30**
  - **Fondos Vivos**: dimensiones y escala DPI correctas en pantallas clonadas/multimonitor, espera real al desbloqueo de sesión de Windows y corrección del interbloqueo (deadlock AB-BA) del hilo monitor.
  - **Quick Look**: soporte integrado para RustyFiles (`state_api` con clase `GPUI::Window` y pipe `QuickLook.App.Pipe`), navegación circular opcional, HTML completo sin recorte a 32 KB y cabecera/tooltips refinados.
  - **Audio y DSP**: selector de salida con bloqueo por atajo local/global (`Ctrl+Mayús+B` / `Ctrl+Mayús+Alt+B`) y prioridad USB con respaldo Wi-Fi para audio al teléfono.
  - **Synapse, Capturas y Configuración**: destinos orbitales a herramientas del ecosistema, menú contextual en el capturador de pantalla, densidad de cuadrícula Bento configurable y escala corregida del diálogo de salida del instalador.

- [x] **v2.0.2 — 2026-11-02**
  - **Aportes y Servicio de Letras con Identidad**:
    - Aportes de letras con auditoría e historial por identidad activa (sin degradación silenciosa a anónimo).
    - Distinción entre publicación de nueva letra y vinculación a obra existente, con publicación y sincronización inmediata de coincidencias exactas.
    - Búsqueda y sincronización de letras tanto en modo anónimo como identificado.
  - **Ecosistema Online y Cuenta Biglex J**:
    - Unificación de cuenta e interruptores independientes de Letras y Wallpapers en Configuración.
    - Autenticación PKCE fluida con retorno asistido `native-return`, cierre automático de pestaña OAuth y confirmación compartida al cerrar sesión.
    - Aislamiento total de sesiones y credenciales entre Prisma y Prisma Dev.
  - **Catálogo de Wallpapers Aurora con Sesión Nativa**:
    - Filtros combinables de formato y visibilidad (General, Mostrar todo, Premium y +18) con reinicio rápido.
    - Canalización nativa de peticiones con cabeceras de sesión seguras y respeto a permisos de servidor.
  - **Refinamiento UI y Material 3 Expressive**:
    - Reorganización ergonómica de la Barra de Progreso en Configuración.
    - Interruptores con pulsación redondeada eliminando recuadros nativos.

- [x] **v2.0.1 — 2026-11-01**
  - **Rediseño del Editor de Etiquetas de Audio**:
    - Distribución 60/40 ergonómica con carátula al 40% (1:1 hasta 350px) y edición en columna única.
    - Integración de detalles técnicos en pestaña General y fila de género y año a dos columnas.
    - Agrupación compacta de pista y disco sin desbordamiento horizontal.
    - Pestaña Letras con botón directo para sincronización interactiva en tiempo real.
    - Consulta y previsualización de carátulas y metadatos en línea desde Apple Music y Deezer.
  - **Servicio Federado de Letras de Biglex J**:
    - Búsqueda federada de canciones y selección explícita de versiones sincronizadas.
    - Modo texto simple y tiempos sincronizados con insignia oficial de biglexj.com.
    - Fallback resiliente a LRCLIB y aportes anónimos.
  - **Selectores Material 3 Expressive**:
    - Rediseño de selectores y menús desplegables con chevrones SVG tonales y radios redondeados.
  - **Fondos Vivos, Synapse y Estabilidad**:
    - Cesión automática de pantalla entre ediciones Stable y Dev.
    - Desglose de metadatos de carpetas en Quick Look.
    - Compatibilidad con lápiz óptico en Windows Ink y arrastre de imágenes web sin archivo local.

- [x] **v2.0.0 — 2026-10-26**
  - **Conmutador Imagen | Vídeo en el Capturador de Pantalla**:
    - Modo vídeo que inicia la grabación al confirmar la región, con selección de fotogramas (24/30/60 fps) y de audio.
    - Grabación nativa con el FFmpeg ya empotrado (GDIGRAB), sin dependencias ni binarios nuevos.
    - Cierre elegante del MP4 escribiendo `q` en la entrada estándar, para no dejar el archivo sin índice.
    - Overlay oculto 220 ms antes de iniciar la captura, para que no aparezca en el vídeo.
  - **Grabar una ventana que se mueve**:
    - Modo título con `-i title=…`: la captura sigue a la ventana aunque se desplace por la pantalla.
    - Ajuste a dimensiones pares, porque H.264 rechaza los rectángulos impares.
    - Sonda de motores a la resolución exacta de la toma y respaldo automático al siguiente motor si uno falla.
  - **Barra flotante de Control de Grabación**:
    - Ventana propia de 320 × 64, siempre encima, con cronómetro y botón «Detener», colocada fuera de la región grabada.
    - Atajo global `Ctrl + Mayús + R` para detener, registrado al arrancar.
  - **Codificador de Hardware y Calidad**:
    - Selector Automático / CPU / NVIDIA / Intel / AMD, con `h264_nvenc`, `h264_qsv` y `h264_amf`.
    - Sonda previa de un fotograma por motor, cacheada por proceso, que evita los falsos positivos de codificadores que arrancan pero no entregan imagen.
    - Presets Alta / Media / Baja (CRF 20, 23 y 28) y límite de altura Original / 1080p / 720p.
  - **Audio del Sistema, Cuenta Atrás, Pausa y Recorte**:
    - Captura por WASAPI loopback entregada a FFmpeg por socket local en PCM, opcionalmente mezclada con micrófono mediante `amix`.
    - Cuenta atrás de tres segundos, pausa y reanudación, y aviso de grabación guardada con acceso a la biblioteca de Vídeos.
    - Recorte instantáneo sin recodificar (`-c copy`), con el corte en el fotograma clave más cercano.
  - **Bóveda Flotante del Sistema (Notch Synapse de cinco espacios)**:
    - Ventana propia siempre encima, de 100 × 3 px en reposo, anclada en el borde superior central del escritorio virtual, con región Win32 y esquinas recortadas.
    - Cinco espacios cuadrados de 106 × 106 px con controles al pasar el ratón o recibir el foco; destinos solo durante el arrastre.
    - Dos elementos fijados protegidos y temporales ordenados por antigüedad, con rotación compartida entre capturas y archivos.
    - Persistencia en `vault.json` entre sesiones, con envío al teléfono, guardado en carpeta, arrastre nativo hacia fuera y pegado con `Ctrl + V`.
  - **Zona de Recepción con Destinos Múltiples**:
    - Menú al soltar con Super Galería, Imágenes, Vídeos, Música, «Abrir con la aplicación predeterminada» y «Mostrar en el Explorador».
    - Vista previa durante el arrastre con nombre, tamaño y número de archivos, y envío en cola a Super Galería.
  - **Ecosistema Aurora en Configuración**:
    - Detección de Aurora Synapse, Ely Intelligence, DaVinci Flow, Luna Fetch y Gallery-DL GUI, con estado de instalación, ruta del ejecutable, presencia del código fuente y acceso directo para lanzarlas.
    - Nueva pestaña Aurora con el origen oficial sin «www», que evita la redirección 307 sin CORS y desbloquea los wallpapers en la app de escritorio, más test de conexión con latencia.
  - **Barras de Progreso, Temas y Herramientas**:
    - Seis estilos nuevos (Binary, Pacman, Glitch, Fire, Tesla y Laser), hasta dieciséis renderizadores, con previsualización en vivo.
    - Fondos Azul Bruma, Blanco Puro / Negro Puro y Prisma Clásico, con par claro y oscuro propio.
    - El Capturador de Pantalla pasa a ser una herramienta conmutable en el panel de Herramientas.
  - **Acerca de Renovado**:
    - Comprobación de actualizaciones real contra la API de Aurora y GitHub Releases, con descarga directa del instalador cuando hay versión nueva.
    - Tarjeta del ecosistema consciente del equipo: estado real de instalación de cada app y arranque desde Acerca de.
    - Rediseño en tres bloques que ocupan la pantalla completa, sin hueco vacío en las tarjetas ni desplazamiento de página, con adaptación por container queries.
  - **Quick Look, Colecciones e Instalador**:
    - Paginador «N / total» para recorrer la selección múltiple del Explorador.
    - Depuración automática en Historial y Favoritos de rutas inexistentes, ocultas o excluidas.
    - Instalador de Windows en Inno Setup, con pantalla única de entrada, progreso y éxito nativos, tema automático, instalación por usuario sin elevación y actualización sin instalación paralela.

- [x] **v1.1.8 — 2026-10-19** · No publicada (integrada en v2.0.0)
  - **Capturador de Pantalla Inteligente y Anotaciones In-situ**:
    - Detección automática de ventanas, selector de región rectangular con guías dimensionales y modo de pantalla completa.
    - Barra de herramientas horizontal ergonómica in-situ con paleta de anotaciones: lápiz libre, flechas directrices, marcos rectangulares y cuadro de texto interactivo.
    - Selector emergente de color con atajo `C` y temporizador de auto-ocultamiento (1500 ms), atajos directos (`V`, `R`, `Q`, `F`) y función de deshacer con `Ctrl + Mayús + Z`.
    - Copia directa al portapapeles sin generar archivos residuales y selección compartida de formato para capturas de pantalla y fotogramas de vídeo: PNG predeterminado, WebP, JPG y ElyX experimental.
    - Atajo global gestionado por el backend: se registra al arrancar la aplicación (funciona en bandeja o minimizada, sin abrir Configuración), la preferencia se persiste en `screen_capture.json`, el estado en pantalla es honesto y, si el atajo elegido está ocupado por otra aplicación, se activa «Mayús + Impr Pant» con aviso explícito.
  - **Soporte Nativo Pionero para Formatos ElyX (.elx), JPEG XL (.jxl) y AVIF**:
    - Decodificador nativo en Rust para el formato de compresión ElyX (`.elx`) basado en ondículas CDF 5/3 y espacio de color YCoCg-R.
    - Integración de decodificación directa de archivos JPEG XL (`.jxl`) e imágenes AVIF con generación inmediata de miniaturas y vista previa en Quick Look sin códecs externos.
  - **Transmisión de Audio Synapse («Usar el teléfono como altavoz»)**:
    - Conexión cifrada sin configuración manual (cero PIN/QR/IP) con Super Galería en dispositivos móviles para retransmitir el audio del sistema y de Prisma.
    - Sincronización continua de carátula, artista y título de pista en la notificación móvil, con controles directos en el Ecualizador y atajo de teclado global.
  - **Prisma Upscaler: Motores Multi-Vendor (AMD FSR 1, NVIDIA NIS, RTX Video y DLSS)**:
    - Incorporación de AMD FidelityFX FSR 1 (EASU + RCAS) y NVIDIA Image Scaling (NIS) con aceleración GPU nativa ultrarrápida sin modelos pesados.
    - Adaptadores para RTX Video Super Resolution y DLSS Neural Rendering (experimental) en GPUs NVIDIA RTX en Windows.
    - Selector dinámico de escalas con soporte para 1x (enfoque puro sin redimensionamiento) e insignias Material 3 Expressive.
  - **Feedback y Desacoplamiento de Guardado en Editor de Imágenes**:
    - Animación y estado de carga visual inmediato al guardar o sobrescribir en `SaveImageDialog` e `ImageEditor`.
    - Ceder ciclo al navegador (`requestAnimationFrame`) para pintar el spinner antes de procesar el canvas pesado de alta resolución.
    - Desacoplamiento del cierre del editor respecto al escaneo global de carpetas en segundo plano, abriendo la vista previa del archivo resultante al instante sin demoras.
  - **Invalidación Reactiva de Miniaturas y Proporciones Bento**:
    - Purga reactiva de caché en `VisualThumbnail` y `VideoThumbnail` ante modificaciones (`modifiedAtMillis`) o guardados.
    - Recálculo dinámico de dimensiones y adaptación automática de cuadrícula bento (horizontal a vertical 9:16 o 3:4) en `VisualCard`.
    - Botón de recarga en catálogo con limpieza total de memoria y re-escaneo directo desde disco.
  - **Navegación Fluida hacia el Conversor Multimedia y Limpieza de Colecciones**:
    - Acceso directo al conversor desde el visor de fotos con el atajo canónico `V`, menú de herramientas y menú contextual.
    - Reproducción y apertura directa de resultados completados (imagen, audio y vídeo) desde la cola de conversión.
    - Limpieza y filtrado automático de archivos inexistentes u ocultos en las vistas de Historial y Favoritos.

- [x] **v1.1.7 — 2026-10-01**
  - Comparador multimedia integrado con modo claro, modo oscuro y colores dinámicos del tema.
  - Flyout de volumen global con ocultación tras dos segundos, visualizador y acceso a la aplicación multimedia.
  - Continuidad al pasar de la última cola a la primera, información musical y disposición estable del reproductor.
  - Vista previa del resultado del conversor, arrastre con miniaturas y ajustes del editor de imágenes.
  - Recuperación de salidas de audio disponibles y atajo global `Ctrl+Mayús+Alt+P`.
  - **Transferencias en Segundo Plano a Super Galería (Móvil)**:
    - Envíos por red local desacoplados de la interfaz: capacidad de ocultar el modal con una píldora flotante animada de progreso en tiempo real.
    - Alternancia inteligente y segura entre botones «Ocultar» y «Cancelar».

- [x] **v1.1.6**
  - **Identidad SMTC Nativa de Prisma y Portadas HD**:
    - Integración en Rust de la API nativa System Media Transport Controls vinculada al HWND de `prisma.exe`, reemplazando el proceso genérico de WebView en el control multimedia de Windows 10/11.
    - Extracción dinámica y rotación de carátulas de alta resolución desde metadatos ID3/FLAC para proyección nítida en el overlay del sistema.
  - **Ergonomía de Volumen, Paleta Cromática y Transporte**:
    - Botón interactivo de alternancia rápida de silencio (`.preview-volume-btn`) en la barra inferior con memoria del nivel previo, icono `volume-mute` y atajo `M`.
    - Barra de progreso con acento tonal coordinado de carátula (`activeColor={palette?.accent}`).
    - Paleta adaptativa de álbum estabilizada al archivo activo (`currentAudioPath`), eliminando parpadeos cromáticos al pausar o reanudar.
    - Sincronización continua de metadatos y controles multimedia SMTC de Windows tanto para música como para vídeo.
    - Desacoplamiento de teclas multimedia de volumen de hardware (`VolumeUp`, `VolumeDown`, `Mute`) para operar con total exclusividad sobre el volumen maestro de Windows, previniendo atenuación accidental en Prisma.
    - Eliminación de bloqueos y parpadeo de opacidad en botones de transporte (play/pause/anterior/siguiente) desacoplando el estado `busy`.
    - Conmutación selectiva de Volume OSD: restringido exclusivamente a reproducción de vídeo nativo, manteniendo la reproducción musical completamente limpia y sin avisos invasivos.
  - **Empaquetado Universal y Portabilidad del Binario**:
    - Inclusión nativa de `libunwind.dll` en el instalador NSIS y en el directorio de salida del target Rust (`build.rs`), erradicando fallos por DLL faltante en instalaciones limpias de Windows.
  - **Ergonomía de Reproducción, Colas y Controles de Vídeo**:
    - Reubicación ergonómica del botón del Ecualizador en la cabecera del reproductor de vídeo (en el centro, entre Favoritos y Papelera).
    - Selector de pistas de audio reposicionado junto a la cola en el extremo inferior derecho; botón de captura de fotogramas en el lateral inferior izquierdo.
    - Eliminación de bordes y destellos en elementos activos de la cola de reproducción en `playback-queue.css`, implementando interacción táctil limpia de Material 3 con micro-escalado suave.
    - Preservación ininterrumpida de reproducción en Picture-in-Picture (PiP) al cerrar o minimizar la ventana principal.
  - **Fidelidad y Verificación Acústica en el Visualizador DSP**:
    - Activación reactiva del visualizador de espectro gobernada por detección de amplitud real (`peak_amp >= 0.0025` ~ -52 dB en Rust WASAPI) para sincronizar únicamente ante sonido verificado (música, vídeo, YouTube, TikTok o audio del sistema).
    - Modo inactivo completamente apagado: barras planas de reposo a 3px en la línea base sin brillo ni oscilación al pausar o detener la reproducción.
    - Limpieza visual del indicador de factor Q en el ecualizador paramétrico eliminando etiquetas LaTeX raw `(Q = 1.527)`.
  - **Gestión Avanzada en Colección de Favoritos**:
    - Badge flotante en hover con botón interactivo de corazón y menú contextual anticlic para desmarcar o gestionar pistas de audio, imágenes y vídeos de forma inmediata, con soporte resiliente incluso para archivos inexistentes o movidos en disco.
  - **Navegación Secuencial Multiformato en Quick Look y Encolado Inteligente de Música Externa**:
    - Exploración secuencial continua de imágenes, vídeos, pistas de audio y documentos dentro de la misma carpeta mediante atajos de teclado (`ArrowLeft` / `ArrowRight`, `PageUp` / `PageDown`) y botones flotantes laterales en la ventana sin salir de la vista previa.
    - Invalidación reactiva de caché al sustituir o editar archivos en caliente (`modifiedMillis`).
    - Encolado inteligente al abrir pistas de audio externas: escaneo de canciones en la carpeta inmediata con orden natural, asignación del nombre de la carpeta contenedora a la cola y reproducción circular continua comenzando por la canción elegida como #1.
  - **Copia al Portapapeles y Ergonomía en Visor de Imágenes y Galería**:
    - Copia directa de imágenes al portapapeles (`Ctrl + C`, botón central en cabecera y menú de herramientas) lista para pegar en mensajería o editores externos.
    - Acción «Copiar imagen» en el menú contextual de la cuadrícula de la galería.
    - Ocultamiento automático de barras de herramientas tras 3 segundos de inactividad garantizado en imágenes panorámicas 16:9 y verticales, con desvanecimiento inmediato al pulsar en área libre.
  - **Proyección de Vídeo con OSDs Universales y Atajos Canónicos**:
    - Atajos de navegación `←` / `→` para saltar de vídeo (como `P` / `N`) y `Mayús + ←` / `Mayús + →` para saltos temporales de 10s con animación direccional Seek OSD.
    - Desacoplamiento total de indicadores OSD respecto al aspect ratio del vídeo: Seek OSD anclado a los laterales de pantalla y Volume OSD en la esquina superior derecha, respondiendo con posicionamiento fijo sin invadir fotogramas verticales ni cuadrados.
  - **Refinamiento de Modo Fijado (*Pin Always-on-Top*) y Blindaje en Vídeo**:
    - Fijación nativa de Quick Look en primer plano (`set_always_on_top`) inmune a desenfoques, cambio de ventanas o pulsaciones en otras aplicaciones del sistema operativo.
    - Actualización reactiva de la vista previa al pulsar `Espacio` sobre otro archivo en el Explorador de Windows manteniendo la ventana fijada abierta.
    - Reseteo atómico de estado fijado al ocultar la ventana (`hide()`), erradicando estados zombis o bloqueos en futuras invocaciones de Quick Look.
    - Eliminación absoluta de parpadeos y recentrados al reproducir clips MKV ejecutando `ffprobe` de forma invisible (`CREATE_NO_WINDOW`) y reutilizando dimensiones en el payload.
  - **Reinicio Desacoplado y Seguro desde la Bandeja del Sistema (*System Tray*)**:
    - Liberación explícita del mutex de instancia única (`tauri_plugin_single_instance::destroy`) y ejecución de supervisor desacoplado para relanzar la aplicación de manera limpia e instantánea sin colisiones de proceso.
  - **Calibración del Espectro DSP y Ergonomía de Presets Acústicos**:
    - **Sincronización Total del Espectro Acústico**: Eliminación de la bifurcación excluyente en `DspEqualizerView` para que las barras dinámicas del visualizador oscilen fluidamente tanto con la reproducción interna de Prisma (Música y Vídeos) como con fuentes globales de audio del sistema (WASAPI Loopback).
    - **Optimización Geométrica de Presets**: Retiro definitivo del badge «Stock» en los perprofiles de fábrica y cálculo matemático exacto de altura (7 presets a 36px con 298px max-height) para garantizar que los 7 presets base queden completamente visibles con holgura y sin barra de scroll vertical.
    - **Estilo Tonal Material 3**: Integración de acentos tonales dinámicos con `--primary` para el selector de preset activo.

- [x] **v1.1.5**
  - **Delegación de Edición Quick Look → Editor Integrado Prisma**:
    - Conexión del flujo de edición entre Quick Look y la suite principal: al pulsar el botón de edición (`[✏️]`) en documentos Markdown o de texto plano, la acción delega instantáneamente a `DocumentViewer` en la ventana principal de Prisma.
    - Apertura directa en modo edición (`split` para Markdown, `code` para texto) con autoenfoque reactivo del `<textarea>` para comenzar a escribir o pegar (`Ctrl + V`) inmediatamente.
    - Persistencia ágil en disco mediante atajo `Ctrl + S` y botones de acción rápida en cabecera y barra de utilidades de Quick Look.
    - Estado de vista previa enriquecido para documentos vacíos con botón directo para redactar o insertar contenido.
  - **Aurora Synapse: Recepción no Invasiva, Notificaciones Nativas y Menú «Enviar con Aurora Synapse»**:
    - Desactivación del desminimizado y apertura forzada (`bring_main_window_to_front` y `open-media`) al recibir archivos por LAN desde el móvil o Super Galería, permitiendo continuidad total del trabajo del usuario.
    - Integración de notificaciones de escritorio en Windows para informar la recepción y guardado en `Downloads/Prisma` con apertura consentida bajo demanda.
    - Registro en shell de «Enviar con Aurora Synapse» (`--synapse-send`) enlazado a `SendToSuperGalleryModal` para transferir archivos a dispositivos LAN con un clic.

- [x] **v1.1.4**
  - **Comparador Multimedia Universal (Vídeos y Música Sincronizados), Instancia Múltiple Flotante y Rescate Tray**:
    - **Comparador Multimedia Universal**: Soporte nativo para confrontación de vídeo con reproducción sincronizada dual y barra de transporte unificada (Play/Pausa, posición temporal, velocidad 0.5x–2x). Comparativa de pistas de música y audio con vinilo animado, carátulas y ecualizador reactivo. Tecnología *Hover Audio Focus* para conmutar sonido dinámicamente con el cursor. Integración directa en el reproductor de vídeo con atajo `C` y clic derecho, y botón «Comparar» en las tarjetas de duplicados de música.
    - **Restricción Estricta por Tipo de Medio**: Prevención total de colisiones entre imágenes, vídeos y audios; adaptación dinámica de ranuras vacías, selectores y diálogos de explorador. Botón de cierre global (X) en todos los estados.
    - **Resiliencia en Buscador de Duplicados**: Corrección del congelamiento de navegación al arrastrar archivos sueltos sobre la zona de escaneo.
    - **Instancia Múltiple Flotante (Pin)**: Exclusiva para imágenes y vídeos, con fijación en primer plano (*Always-on-Top*), sin duplicar iconos en la barra de tareas de Windows (`skip_taskbar: true`), oculta en instancias secundarias y con intercambio continuo y fluido desde el Explorador de Windows sin pérdida de foco.
    - **Blindaje de Renderizado Quick Look**: Incorporación de `QuickLookErrorBoundary` para aislamiento de excepciones en visores, soporte de estados de error/carga en `QuickLookImage` con botón de reintento interactivo, decodificación segura (`decoding="auto"`) y atajo de recarga rápida (`F5` / `Ctrl + R`).
    - **Opción de Rescate en Bandeja de Sistema**: Acción «Reiniciar Prisma» (`app.restart()`) en el menú del System Tray para refrescar la app al vuelo ante cualquier eventualidad.
    - **Soporte de Códecs y Estabilidad**: Compatibilidad extendida para vídeo QuickTime `.mov` (CineForm/Apple ProRes) con proxy transparente en caché ultrarrápida y corrección del atajo `Escape` en el reproductor de vídeo principal.

- [x] **v1.1.3**
  - **Super-Resolución Neuronal por IA en Segundo Plano (Prisma Upscaler Vulkan)**:
    - Inferencia nativa y silenciosa (`realesrgan-ncnn-vulkan.exe`) con flag `CREATE_NO_WINDOW`, ejecutando super-resolución por GPU sin abrir consolas ni ventanas externas.
    - Tiling adaptativo anti-OOM (64 ➔ 32) para estabilidad en cualquier GPU (integradas AMD Radeon 780M / Intel Iris y dedicadas NVIDIA RTX / AMD Radeon).
    - Redimensionamiento Lanczos3 de alta fidelidad para factores 2x y 3x preservando la máxima fidelidad en bordes y texturas.
    - Visualizador interactivo de super-resolución (`UpscaleComparisonSlider`): deslizador de pantalla dividida (*Split Slider*), cronómetro en vivo y acciones directas («Abrir Carpeta», «Volver a Escalar» y «App Desktop»).
  - **Buscador de Duplicados: Comparativa Cruzada Estricta y Modo Compacto Dual**:
    - Comparativa cruzada estricta (Base vs Depurar) en Rust: discriminación de origen (`classify_path`), eliminación de falsos positivos intra-carpeta (evita comparar archivos de Base contra Base o Depurar contra Depurar) tanto en hash exacto como en similitud perceptual visual (dHash) y acústica (Lofty).
    - Barra compacta dual inteligente al seleccionar carpetas: reducción de más del 60% de la altura vertical de la cabecera (de ~130px a ~44px), con cápsulas tonales (Base intacta en verde esmeralda y A Depurar en naranja vibrante), rutas legibles, intercambio instantáneo (`⇄`), soporte de arrastrar y soltar nativo y conmutador de expansión/colapso.
  - **Suite de Comparación de Imágenes: Ranura de Espera, Selector Compacto y Drag & Drop Universal**:
    - Ranura interactiva vacía para Slot B con zona de soltado y botones para Biblioteca y Explorador, eliminando el emparejamiento aleatorio al abrir comparaciones.
    - Modal intermedio compacto (`ImageComparisonSourceModal`) para añadir o cambiar fotos con soltado directo y selector ligero de fuentes.
    - Soporte nativo de Arrastrar y Soltar (*Drag & Drop*) Win32/Tauri v2 en todas las ranuras, selectores y mitades de pantalla activas.
    - Filtrado por carpetas en selector, miniaturas nativas con caché LRU y renderizado progresivo por lotes.
  - **Personalización y Variantes de Color de Fondo**:
    - Variantes de fondo reactivas en Configuración (`prisma`, `neutral`, `miku`).

- [x] **v1.1.2**
  - **Buscador y Comparador de Duplicados Multimodal (Imágenes, Vídeos y Música), Hero Dropzone Central y Quick Look Ampliado**:
    - Motor multimodal de duplicados con conmutador tri-modal (`[🎵 Música]`, `[🖼️ Imágenes]`, `[🎬 Vídeos]`).
    - Detección acústica inteligente para música: pipeline híbrido de dos niveles (Hash binario exacto en streaming y metadatos Lofty normalizados con tolerancia temporal de duración $\pm 3.5\text{ s}$).
    - Scoring Hi-Res de audio: priorización automática de formatos sin pérdida (FLAC, WAV, ALAC con 1,000,000 pts base) y tasas de bits superiores (320 kbps) para conservar la mejor versión de audio y depurar copias comprimidas.
    - Detección por hash y similitud perceptual (dHash 64 bits con tolerancia porcentual) para imágenes y vídeos, con visor de comparación interactivo frente a frente integrado (`ImageComparisonModal`).
    - Comparativa cruzada de 2 carpetas (Base vs Depurar) para proteger una carpeta base intacta y depurar o actualizar carpetas externas.
    - Acciones flexibles en lote e individuales: selección masiva por grupo tri-state (`[-]`, `[✓]`, `[ ]`), traslado a carpeta de respaldo o cuarentena y envío directo a la papelera del sistema (`trash`).
    - Hero Dropzone Central interactivo y barra compacta de 36 px: eliminación del espacio superior desperdiciado, haciendo que todo el cuadro central vacío sirva como zona de arrastre y clic para examinar carpetas, dejando el 100% de la altura de pantalla libre para explorar duplicados.
    - Hero Dropzone interactivo aplicado a la cola vacía del Convertidor Prisma.
    - Pestaña «Herramientas» en Configuración para conmutar la visibilidad modular de utilidades integradas y acceso directo a Duplicados en la barra lateral principal.
    - Quick Look para Documentos, PDFs, Libros y archivos comprimidos (.zip) con dimensionamiento reactivo al 70% de ancho y 80% de alto del monitor, botón «Editar» en editor predeterminado de Windows y botón «Abrir» en DocumentViewer.
    - Arrastrar y Soltar (Drag & Drop) universal restaurado en toda la suite sin bloqueos de cursor ni restricciones.
    - Soporte nativo OLE de arrastre de carpetas en herramientas (Renombrador, Conversor y Duplicados) mediante receptor Win32 `IDropTarget` (`CF_HDROP`) con re-registro dinámico al enfocar la ventana.
- [x] **v1.1.1**
  - **Quick Look: Precisión de Dimensiones, Apertura Fluida con Póster Nativo, Cache-Busting y Soporte para Archivos Sobrescritos**:
    - Corrección del GUID de `PKEY_VIDEO_FRAME_WIDTH`/`HEIGHT` en Windows Shell (`0x64440491`), límites de seguridad de resolución y fallback nativo a `ffprobe` para prevenir ventanas desproporcionadas.
    - Generación nativa de póster en el primer fotograma (`video_poster_url`) para apertura instantánea y eliminación del parpadeo negro, con tamaño de ventana inicial discreto y adaptativo (`560x360`).
    - Cache-busting dinámico (`?v=${size}_${modified}`) y liberación de streams para resolver la pantalla negra al previsualizar vídeos re-renderizados o sobrescritos desde DaVinci Resolve.
    - Tarjeta de error amigable con botón de reintento y acción «Abrir en reproductor completo».
    - Adopción de perfiles ligeros `[profile.dev]` y scripts `cargo sweep` según la Documentación Core, liberando más de 39 GB en el directorio `target/`.
- [x] **v1.1.0**
  - **Convertidor Multimedia por Lotes, Calidad Lossless Dedicada (FLAC/WAV) y Selectores M3 Expressive**:
    - Motor ampliado de conversión por lotes con integración FFmpeg nativa para extracción de vídeo a audio multiformato (MP3, FLAC, WAV, AAC, OGG, M4A), transcodificación de vídeo (H.264, HEVC/H.265, AV1, copia directa de stream y reescalado de resolución) y transcodificación de audio.
    - Soporte canónico y especializado para audio sin pérdida (*Lossless*): eliminación de bitrates con pérdida en FLAC y WAV, aplicando compresión lossless máxima Nivel 8 bit-perfect para FLAC y codificación PCM de 24 bits Hi-Res / 16 bits CD para WAV.
    - Estandarización del componente de selector personalizado `CustomSelect` (Material 3 Expressive) en todo el Convertidor Prisma, sustituyendo controles predeterminados del sistema por menús desplegables con micro-animaciones fluidas, elevación contextual `z-index`, rotación de chevron y marca de verificación activa.
    - Formalización de `CustomSelect.tsx` y `custom-select.css` en `src/shared/ui/` como átomo reutilizable centralizado del proyecto con soporte para temas dinámicos claro y oscuro.
    - Unificación del control del Ecualizador DSP en `VideoPlayer` con conmutación física de salida de audio en tiempo real (`setSinkId`), elevación de capas a prueba de solapamientos (`z-index: 100010`) y desconexión segura de pantalla completa al abrir ajustes acústicos.
    - Perfeccionamiento dinámico del toast de captura de fotogramas (`.video-snapshot-toast`), adaptando su anclaje a 28 px sin controles y 136 px con controles activos, más optimizaciones de rendimiento en Quick Look.
- [x] **v1.0.9**
  - **Captura de Fotogramas (Snapshot estilo VLC), Navegación Cuadro a Cuadro y Destino de Assets**:
    - Captura nativa del fotograma activo de vídeo a resolución completa (sin pérdida ni degradación) en formatos PNG, WebP y JPEG, con nombres estructurados y timestamp (`Prisma_snap_[título]_[tiempo].[ext]`).
    - Navegación cuadro a cuadro precisa con atajos <kbd>F</kbd> (+1 fotograma) y <kbd>Shift</kbd> + <kbd>F</kbd> (-1 fotograma), junto con soporte secundario <kbd>E</kbd> / <kbd>Shift + E</kbd> y teclas coma / punto (<kbd>,</kbd> / <kbd>.</kbd>).
    - Configuración en Ajustes > General para seleccionar la carpeta de destino personalizada (o restablecer a Imágenes de Windows) y el formato predeterminado mediante chips interactivos.
    - Notificación flotante con miniatura, tiempo exacto y botón «Mostrar» calibrada verticalmente sobre la barra de reproducción para evitar bloqueos del depurador de tiempo, e integración nativa con Windows Explorer mediante `/select,` para resaltar el archivo recién guardado.
- [x] **v1.0.8**
  - **Modo DSP Global de Sistema, Graves Dual-Mono, Ruteo Universal, Descargador de Letras Sincronizadas y Continuidad Acústica**:
    - Motor nativo puro en Rust de captura y renderizado en tiempo real con latencia ultrabaja (~10 ms) mediante WASAPI Loopback para interceptar y procesar el audio de todo Windows (YouTube en Chrome/Edge, Spotify, navegadores y videojuegos).
    - Análisis y calibración matemática inspirada en la arquitectura FxSound con limitador predictivo *lookahead* a -0.17 dBFS y compresión suave RMS sin clipping ni distorsión por sobrecarga.
    - Algoritmo de pegada de graves centrado en fase (*Dual-Mono HyperBass* a 90 Hz $Q=2.5$ y 55 Hz $Q=2.2$ tras el ensanchamiento estéreo), eliminando fugas hacia los laterales.
    - Ruteo universal compatible con `MIXLINE`, DACs, altavoces y auriculares, con exclusión del propio endpoint de Prisma para evitar bucles.
    - Descargador masivo por lotes de letras sincronizadas con timestamps (`.lrc` para Karaoke) vía LRCLIB, con limpieza automática de títulos, omisión de pistas existentes, escritura de archivos compañeros en UTF-8 y panel de monitoreo interactivo.
    - Arquitectura persistente `DspProvider` y sincronización en memoria en Rust (`matches_devices`) para reproducción ininterrumpida sin micro-cortes al navegar entre pestañas.
    - Motor Web Audio API de alta fidelidad conectado al reproductor de vídeo HTML5 con preservación de filtros en modo Picture-in-Picture.
    - Actualización oficial del lema e identidad: *Prisma · Tu espacio de multimedia* y *Prisma Audio Enhancer (Prisma Audio Engine)*.
- [x] **v1.0.7**
  - **Renombrador Masivo con Reglas Apiladas, Sincronización Synapse LAN/P2P, Motor Nativo Rust y Estandarización de Scripts**: Rediseño ergonómico del Renombrador Masivo con disposición "un elemento por línea", menús desplegables de ancho completo y panel de plantillas; soporte integral de deep links y Handoff móvil en Aurora Synapse con balizas UDP automáticas; motor de conversión de imágenes nativo en Rust puro (`Lanczos3`) para WebP/PNG/JPG; iconografía oficial actualizada y adopción del estándar universal de scripts y alias de compilación en `package.json`.
- [x] **v1.0.6**
  - **Quick Look Multiformato, Inspector EXIF Nativo, EPUB/ZIP y Visor Enriquecido**: Navegación continua con flechas sin robo de foco (`SW_SHOWNOACTIVATE`), previsualización estructurada de archivos ZIP/7Z/RAR con búsqueda, soporte de libros EPUB con portada 3D y capítulos, motor nativo puro de EXIF fotográfico, panel lateral de información técnica en el visor de fotos (`I`), alternancia reactiva de colas musicales y renderizado fluido sin recortes artificiales.
- [x] **v1.0.5**
  - **Menús de Herramientas Modulares, Zoom Ultra Amplio (5%), Suite de Comparativa A/B e Integración Nativa**: Menús desplegables con diseño glassmorphic en imágenes y vídeos, persistencia inteligente de controles en pantalla, zoom fotográfico desde el 5% con desplazamiento suave, alineación compacta en comparativa A/B, comando nativo de selección en el Explorador de Windows y nuevo icono de alto contraste con fondo blanco.
- [x] **v1.0.4**
  - **Inicio Estable, Wallpapers Aurora Adaptables y Música Consistente**: carga inicial escalonada, posiciones estables en Inicio, visor de wallpapers proporcional, defensas para recursos no autorizados, metadatos musicales respetados, colas refinadas y estados interactivos coherentes. Publicación confirmada por Biglex el 24 de agosto de 2026.
- [x] **v1.0.3**
  - **Wallpapers Bento con Títulos en Hover, Visor Maximizado 80%x90%, Micro-interacciones Táctiles y Contraste Adaptativo**: Perfeccionamiento visual del catálogo de Wallpapers Aurora con tarjetas limpias en reposo y títulos/metadatos animados en hover, visor modal maximizado al 80% de ancho y 90% de alto de pantalla sin franjas residuales, físicas de resorte en transporte multimedia, corrección integral de contraste e inversión cromática de textos en botones para modo Claro y Oscuro, transiciones asíncronas de vídeo sin pausas ni desaparición de cursor, simplificación del visor de letras y centralización de versión.
- [x] **v1.0.2**
  - **Suite de Comparativa de Imágenes, Modo Desarrollo Aislado, Bento Grid 12-Columnas y Suite Musical Aurora Online**: Suite de Comparativa de Imágenes Multimodal (Cortina Deslizante, Lado a Lado, Alternancia Rápida a 60 Hz y Diferencia/Relieve) con zoom pareado al 500%, desacople de ventanas de Quick Look independientes, modo de desarrollo concurrente con aislamiento de perfil (`dev_profile/`), Bento Grid denso adaptable para Wallpapers 4K, suite online desglosada en Música, Instrumentales y Karaokes con test de ping en tiempo real, y optimización de renderizado en `MediaProgressBar` con `ResizeObserver` sin parpadeos ni layout thrashing.
- [x] **v1.0.1**
  - **Ecosistema Luna Fetch & Gallery-DL, Aurora Synapse Apps Hub, Convertidor por Lotes y Álbumes Inteligentes**: Centros de herramientas dedicados para Luna Fetch y Gallery-DL GUI con analizador y envío rápido de enlaces o galerías masivas con 4 estructuras de carpetas, panel de aplicaciones vinculadas en Aurora Synapse con iconos empaquetados y estado de sinergia, integración del Convertidor Prisma con soporte por lotes y carpetas completas, menú contextual para conversión directa, agrupación de música por etiquetas de álbum con vista de detalle dedicada, doble interacción en tarjetas, selector de densidad de altura en configuración y perfeccionamiento de alta precisión en Quick Look para Windows 11 con pestañas.
- [x] **v1.0.0**
  - **Lanzamiento oficial de Prisma**: Estación multimedia local-first integral para Windows. Reproducción de audio de alta fidelidad, reproductor de vídeo con PiP, visor y editor de imágenes, Quick Look universal, **Bibliotecas Modulares Personalizables** con lector y editor interactivo in-app (*Split View*, fuentes y zoom), **Editor de Tags ID3/Metadatos (Prisma Tag Editor)**, **Editor Visual y Sincronizador de Letras LRC (LyricsEditor)**, **Visor de Metadatos EXIF fotográfico**, listas universales M3U/PLS/XSPF y control remoto LAN mediante Aurora Synapse.


### Barra superior Synapse — notch de cinco espacios (2026-10-22)

Implementación local y comprobación visual en Tauri aislado: 100×3 px, apertura por proximidad, cinco espacios, fijar/temporal/teléfono y capturas recientes. [Proceso y aceptación pendiente](process/active/2026-10-22_boveda_flotante_del_sistema/PLAN.md). Pendientes de aceptación real: arrastre Explorador/navegador y recepción en el teléfono.

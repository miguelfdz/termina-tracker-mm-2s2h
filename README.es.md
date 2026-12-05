<p align="center">
  <img src="switch/assets/TerminaTracker.jpg" width="180" height="180" alt="Portada de Termina Tracker con un diario abierto, la máscara de Majora y un marco dorado">
</p>

# Termina Tracker

[English](README.md) · Español

Termina Tracker es una herramienta independiente para partidas vanilla de **Majora's Mask en 2Ship2Harkinian**. Lee archivos JSON `2S2H_SAVE` v7 en modo de solo lectura y muestra qué recompensas están recolectadas, pendientes o indeterminadas.

## Vista previa

Capturas de Windows en inglés con una partida de demostración y los iconos rediseñados.

**Diario de progreso**

![Diario de progreso con piezas de corazón pendientes por zona, contadores y una pista abierta con sus requisitos](docs/screenshots/windows-progress-journal.png)

<details>
<summary>Selector de partidas y lista de canciones</summary>

**Selector de partidas**

![Perfil de demostración con corazones, rupias, contadores de colección, restos de jefes y recompensas de las Grandes Hadas](docs/screenshots/windows-save-picker.png)

**Lista de canciones**

![Categoría de canciones con iconos rediseñados y estados de recolección](docs/screenshots/windows-songs.png)

</details>

## Descargas

Las [descargas de Windows y Nintendo Switch](https://github.com/miguelfdz/termina-tracker-mm-2s2h/releases/latest) incluyen la portada de Termina Tracker, un cielo violeta y gráficos propios para los checks. Los paquetes se distribuyen sin ROMs, recursos del juego ni partidas personales.

Consulta los [iconos individuales del proyecto](switch/assets/icons/).

- **Windows:** extrae el ZIP completo, abre `TerminaTracker.exe` y pulsa **O** para elegir un JSON. Pulsa **F2** o el botón **ES** para usar el español.
- **Switch:** copia el NRO a `/switch/TerminaTracker/TerminaTracker.nro` de la SD y ábrelo desde Homebrew Menu. Pulsa **−** para cambiar de idioma.

El diario agrupa las piezas de corazón por zona y muestra contadores de progreso. Pulsa **Y** para ver también los checks recolectados y **X** para abrir una pista. Consulta la [guía de compilación](switch/README.md) y las [notas de validación](VALIDATION.md) en inglés.

## ¿Por qué Rust?

Termina Tracker empezó como un pequeño script en Rust. Rust nos permite representar los datos de la partida con tipos explícitos y probar las reglas de detección por separado de la interfaz, incluso cuando faltan datos o hay información contradictoria.

Windows y Nintendo Switch usan el mismo detector en Rust. La compilación lo convierte a WebAssembly, lo traduce a C con `wasm2c` y enlaza el código generado con la app SDL en ambas plataformas. Consulta la [guía de compilación](switch/README.md).

---
title: Funciona con
layout: default
parent: Inicio
nav_order: 2.6
---

# Funciona con
{: .no_toc }

Aplicaciones y herramientas de terceros que funcionan con BlueCaster, según han informado sus autores o usuarios en los issues.

{: .warning }
> Estas herramientas **no forman parte de BlueCaster**. El proyecto BlueCaster no las crea, no las prueba y no les da soporte. Solo aparecen porque alguien informó de que funcionan con BlueCaster.
>
> - No asumimos ninguna responsabilidad si una herramienta no funciona, deja de funcionar tras actualizar cualquiera de los dos programas o causa algún problema.
> - Consulte la licencia y la documentación propias de cada proyecto.
> - Informe primero de los problemas de una herramienta al proyecto de esa herramienta.

## Contenido
{: .no_toc .text-delta }

1. TOC
{:toc}

## Aplicaciones y herramientas

| Herramienta | Qué hace con BlueCaster | Requisitos | Licencia | Informado por |
|:--|:--|:--|:--|:--|
| [EncoDeck](https://github.com/TIANLI0/EncoDeck) | Control de auriculares para OPPO, Sony, HUAWEI, Xiaomi y otros ([detalles](#encodeck)) | EncoDeck 1.11.0 o posterior | GPL-3.0 | Su autor, [#194](https://github.com/SeiyaFunaokaJP/BlueCaster/issues/194) |

### EncoDeck

- Control de auriculares: batería, control de ruido, EQ y gestos.
- Se conecta a la canalización del núcleo como segundo cliente. Desde ahí, EncoDeck:
  - muestra el estado de la transmisión y el códec,
  - inicia y detiene perfiles,
  - ajusta el volumen AVRCP y
  - ayuda a asignar WinUSB.
- Los ajustes de los auriculares viajan por el propio enlace Bluetooth de BlueCaster mediante el paso directo RFCOMM.
- El paso directo RFCOMM requiere BlueCaster 2.0.2-beta.10 o posterior. Hasta ahora solo se ha probado en el emulador.

## Añadir una herramienta

¿Ha creado o encontrado una herramienta que funciona con BlueCaster? Cuéntenoslo en un [issue](https://github.com/SeiyaFunaokaJP/BlueCaster/issues) con:

- su nombre y un enlace,
- su licencia,
- lo que hace con BlueCaster y
- las versiones que probó.

Aparecer aquí no es una reseña ni una recomendación.

## Para autores de herramientas

Las herramientas se comunican con el núcleo por la misma canalización con nombre de cada usuario que usa la ventana de BlueCaster. **[Integración (IPC)](integration)** describe:

- el protocolo,
- los métodos pensados para herramientas,
- el paso directo RFCOMM y
- las reglas de compatibilidad (comprobación de funciones, el cambio de nombre de la canalización en 3.0.0).

{: .note }
El protocolo y el núcleo aún pueden cambiar entre versiones.

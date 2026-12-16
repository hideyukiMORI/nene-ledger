# Microsoft Store · es

> Microsoft Store listing draft for NeNe Ledger 1.6.0 (not submitted).

## Product name

NeNe Ledger

## Short description

Edita archivos CSV y TSV sin perder los ceros iniciales. Detecta duplicados, suma cantidades y guarda las filas visibles en otro archivo.

## Description

NeNe Ledger es un editor de tablas CSV y TSV para Windows. Conserva los códigos, los números largos y los textos que parecen fechas tal como están escritos. Puedes consultar las primeras filas mientras se crea el índice en segundo plano.

Usa el menú de cada columna para ordenar, filtrar y consultar estadísticas. Oculta algunas filas y compara la suma de las filas visibles con el total de la columna. Al pulsar Ctrl+S se guardan también las filas ocultas. Para guardar solo las visibles en otro archivo y en el orden en que aparecen, pulsa F1 y escribe :save-visible.

Comprueba los campos obligatorios, el número de dígitos, las fechas y los valores duplicados. Salta a las celdas que incumplan las reglas. Antes de unificar fechas o sustituir texto en una columna, revisa un ejemplo y el número de cambios. Las reglas de transformación se aplican también a las filas ocultas y a los valores que introduzcas después. Si guardas con reglas activas, se borra el historial de deshacer.

Puedes calcular una columna mediante una fórmula. El CSV guarda los resultados y puedes exportar las fórmulas por separado. Busca y reemplaza con expresiones regulares. Trabaja con UTF-8, UTF-16, Shift_JIS y EUC-JP, entre otras codificaciones. Antes de guardar, la aplicación avisa si hay caracteres que no se pueden representar o que podrían cambiar al volver a abrir el archivo.

Funciona sin conexión y sin cuenta. La interfaz está disponible en español, japonés, inglés, chino simplificado, chino tradicional y coreano.

La licencia NeNe Ledger 1.0 permite el uso gratuito. Las versiones modificadas deben conservar la atribución. Solo se permite la distribución gratuita. Se prohíbe la venta y no se ofrece garantía.

## Current limitations

- Para guardar las filas visibles por separado se necesita un índice completo y entre 1 y 100 000 filas de datos visibles.
- Las columnas calculadas admiten tablas de hasta 100 000 filas, incluidos los encabezados y el preámbulo. Tras editar los datos de origen, hay que volver a calcular manualmente.
- Algunas estadísticas de tablas grandes se marcan como estimaciones.

## What's new (1.6.0)

Compara dos CSV mediante una o varias columnas clave. Desde las excepciones puedes ir a las filas originales o exportar las excepciones a un CSV nuevo. Guarda las reglas por nombre de encabezado y revisa las columnas antes de reutilizarlas. Consulta el recuento de cambios antes de guardar.

Se compara el texto exacto. Los límites para ambos archivos en conjunto son 250 000 filas, 1 000 000 de celdas seleccionadas y 64 MiB en UTF-8. Las claves duplicadas se marcan para revisión sin emparejarlas automáticamente.

## Product features (up to 20, 200 characters each)

- Compara dos vistas en paralelo o una encima de otra y sincroniza el desplazamiento si lo deseas
- Conserva los ceros iniciales y el texto original
- Filtra, ordena y suma por columnas
- Guarda las filas visibles en un archivo independiente
- Comprueba la longitud de los códigos, los campos obligatorios y los duplicados
- Previsualiza conversiones de fechas y texto
- Calcula columnas con fórmulas
- Comprueba la codificación antes de guardar
- Edita sin conexión ni cuenta

## Keywords (up to 7)

CSV, TSV, tablas, editor, duplicados, codificación, filtros

## Category

Productivity

## Screenshot captions

- Consulta las existencias sin perder los ceros iniciales de los códigos.
- Mantén la primera fila a la vista a la izquierda y desplázate por la derecha.
- Sincroniza el desplazamiento para comparar las existencias del artículo 000003 en diciembre y noviembre.
- En la vista vertical, los detalles muestran 63 unidades en diciembre y 51 en noviembre.

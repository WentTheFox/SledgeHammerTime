<?php

return [
  'seoDescription' => 'Genera marcas de tiempo para mensajes de chat de Discord',
  'changeLanguage' => 'Cambiar Idioma',
  "notFound" => [
    "heading" => "Página no encontrada",
    "content" => "No hay resultados para mostrar.",
    "suggestions" => [
      "heading" => "¿Buscando algo más?",
      "description" => "Aquí van algunas páginas que te pueden ayudar:",
      "picker" => "Selector de Marcas de Tiempo",
      "botInfoDescription" => "Información sobre la aplicación de Discord y comandos disponibles",
      "discordCta" => "¿Crees que falta algo? Únete al servidor de Discord y háznoslo saber.",
      "discordButton" => "Unirse al Servidor de Discord",
    ],
  ],
  "maintenanceMode" => [
    "heading" => "Modo de mantenimiento",
    "content" => [
      'pleaseWait' => "La aplicación se está actualizando actualmente, por favor intenta de nuevo en unos segundos.",
      'joinSupportServer' => "Si el problema persiste por más de unos minutos, por favor únete al servidor de soporte de Discord y avísanos.",
      'contactDeveloper' => "Si el problema persiste por más de unos minutos, por favor contacta al desarrollador y avísale.",
    ],
    'autoReload' => 'La página se recargará automáticamente <1/>',
    'reloadButton' => 'Recargar manualmente',
    "supportServerButton" => "Servidor de soporte",
    "contactDeveloperButton" => "Contactar al desarrollador",
    "statusPageButton" => "Página de Estado",
  ],
  'incompleteTranslations' => 'Las traducciones están incompletas',
  'contributeTranslations' => 'Contribuye',
  'timezoneBadge' => [
    'currently' => 'Observado actualmente',
    'atPickedDate' => 'Observado en el momento elegido',
    'currentlyAndAtPickedDate' => 'Observado actualmente y en el momento elegido',
  ],
  'copyToClipboard' => 'Copiar al portapapeles',
  'copiedToClipboard' => '¡Copiado al portapapeles!',
  'jsDisabled' => [
    'title' => 'JavaScript es necesario',
    'body' => "Su navegador no soporta JavaScript o está actualmente deshabilitado. Algunos navegadores deshabilitan JavaScript por defecto por razones de seguridad, pero es necesario para esta aplicación. Por favor, actívelo y actualice la página o utilice un navegador diferente.",
  ],
  'privacyUpdated' => [
    'title' => 'Privacy Policy updated.',
    'body' => 'We now measure performance to find errors and slow pages. You can opt out in the <1>Privacy Policy</1>.',
  ],
  'requestFailed' => [
    'title' => 'Something went wrong.',
    'body' => 'If it keeps happening, include this reference when you report the problem:',
  ],
  'readOnly' => [
    'title' => 'Read-only mode.',
    'body' => 'Everything can still be viewed, but changes such as saving settings or logging in are not possible right now.',
  ],
  'nav' => [
    'menu' => 'Menú',
    'botSettings' => 'Ajustes de la aplicación',
    'profile' => 'Perfil',
    'api' => 'API',
    'legal' => 'Información legal',
    'analytics' => 'Analíticas',
  ],
  'sidebar' => [
    'inputSettings' => [
      'title' => 'Ajustes de entrada',
      'naturalLanguageInput' => [
        'label' => 'Campo de entrada @time',
        'description' => 'Permite manipular la marca de tiempo seleccionada con lenguaje natural (ej. «en 5 horas») mediante un campo de entrada de texto libre adicional. Similar a la nueva etiqueta @time de Discord. Solo se admite un número limitado de idiomas.',
      ],
      'customDateInput' => [
        'label' => 'Entrada de fecha personalizada',
        'description' => "Reemplaza la entrada de fecha predeterminada del navegador con una personalizada.",
      ],
      'customTimeInput' => [
        'label' => 'Entrada de hora personalizada',
        'description' => "Reemplaza la entrada de hora predeterminada del navegador con una personalizada. Esto es especialmente útil si tienes problemas para seleccionar la hora en navegadores móviles.",
      ],
      'separateInputs' => [
        'label' => 'Entradas separadas',
        'description' => "Muestra dos entradas diferentes para la fecha y la hora en lugar de una combinada (que no es compatible con algunos navegadores)",
      ],
      'flatUi' => [
        'label' => 'Aplanar interfaz',
        'description' => "Desactivar efectos de sombra y altura en campos de entrada y botones",
      ],
      'timezoneStickyHeaders' => [
        'label' => 'Cabeceras de grupos de zonas horarias',
        'description' => 'Mostrar cabeceras de grupo pegajosas (por ejemplo, América, Europa) en el desplegable del selector de zona horaria.',
      ],
      'hourCycle' => [
        'label' => 'Formato de hora',
        'description' => 'Cambia como se muestra la hora en toda la aplicación, incluyendo la entrada de hora personalizada y las previsualizaciones.',
        'options' => [
          'default' => 'Lenguaje por defecto',
          'h12' => '12-hora',
          'h24' => '24-hora',
        ],
      ],
      'firstDayOfWeek' => [
        'label' => 'Primer día de la semana',
        'description' => 'Cambie qué día debe considerarse el primer día de la semana en el calendario de la entrada de fecha personalizada.',
        'options' => [
          'default' => 'Lenguaje por defecto',
        ],
      ],
      'advancedSettings' => 'Configuración de entrada avanzada',
    ],
    'timeSync' => [
      'title' => 'Sincronización de hora',
      'status' => [
        'syncing' => 'El reloj de tu sistema se está sincronizando actualmente con nuestros servidores, por favor espera.',
        'accurate' => 'El reloj del sistema es preciso.',
        'potentiallyWrong' => 'El reloj de tu sistema podría estar mal.',
        'value' => 'La diferencia entre la hora local y la del servidor es :offset.',
      ],
      'details' => 'Detalles',
      'syncButtonLabel' => 'Sincronizar',
      'roundTripDuration' => 'Duración del viaje de ida y vuelta',
      't0' => 'La marca de tiempo del cliente en el momento de la transmisión de la solicitud',
      't1' => 'La marca de tiempo del servidor en la recepción de la solicitud',
      't2' => 'La marca de tiempo del servidor en la transmisión de la respuesta',
      't3' => 'La marca de tiempo del cliente en la recepción de la respuesta',
      'timestampValue' => ':value s',
      'offsetAmount' => ':offset ms',
      'networkOffsetCell' => 'Desfase detectado (a través de la red)',
    ],
    'localSettings' => [
      'title' => 'Configuración local',
    ],
    'credits' => [
      'title' => 'Créditos',
      'developedBy' => 'Desarrollado por <1></1>',
      'using' => 'Utilizando <1></1>',
      'fontAwesomeFree' => 'Font Awesome Free',
      'laravel' => 'Laravel',
      'vueJs' => 'Vue.js',
      'dateFns' => 'date-fns',
      'vueTippy' => 'VueTippy',
      'chrono' => 'chrono',
      'hammerTimeCss' => 'HammerTimeCSS',
      'translatedBy' => 'Traducciones por <1></1>',
      'openSourceSoftware' => 'Software de código abierto',
      'viewSourceCode' => 'Ver código fuente',
      'notAffiliated' => 'Este proyecto no está afiliado con Discord.',
      'status' => 'Estado del Servicio',
    ],
    'themeButton' => [
      'dark' => 'Tema oscuro',
      'light' => 'Tema claro',
      'system' => 'Usar tema del sistema',
    ],
  ],
  'designEditor' => [
    'title' => 'Editor de diseño',
    'description' => 'Puedes ajustar muchos aspectos de la apariencia del sitio web usando los campos en la tabla de abajo. Los nombres de las variables están basados en identificadores del código y por lo tanto no pueden ser traducidos. Los valores se restablecerán al actualizar la página.',
    'designPageLink' => 'Página de diseño',
    'exportInfo' => 'Puedes exportar tus cambios a un archivo UserStyle, que puede usarse con una extensión como <1>Stylus</1> para personalizar la apariencia de la aplicación permanentemente. Ten en cuenta, sin embargo, que estas variables pueden cambiar en cualquier momento, requiriendo que actualices manualmente tus estilos personalizados.',
    'export' => 'Exportar como UserStyle',
    'variableColumnHeader' => 'Variable CSS',
    'valueColumnHeader' => 'Valor',
  ],
];

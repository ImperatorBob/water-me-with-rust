use super::Text;

pub const DISCLAIMER: &str = "Pautas para tu propia valoración, no un diagnóstico a distancia. Ante daños graves o poco claros, consulta con un vivero o especialista.";

pub const TEXTS: &[Text] = &[
    Text {
        title: "Hojas amarillas",
        signs: &[
            "Las hojas viejas inferiores amarillean de forma uniforme",
            "Las hojas jóvenes siguen verdes o se ven pálidas",
            "Con sustrato mojado, las hojas también se marchitan o caen",
        ],
        causes: &[
            "Demasiada agua y un sustrato compacto y siempre húmedo",
            "Falta de nutrientes o abonado con un ritmo inadecuado",
            "Poca luz, sobre todo en invierno",
        ],
        actions: &[
            "Comprobar el sustrato con el dedo antes de regar y regar solo cuando se haya secado",
            "Revisar el envés de las hojas en busca de plagas",
            "Retirar las hojas amarillas y ajustar el abonado a la época de crecimiento",
        ],
        prevention: &[
            "Usar una maceta con agujero de drenaje y un sustrato permeable",
            "Elegir un lugar luminoso con luz indirecta",
        ],
    },
    Text {
        title: "Puntas marrones",
        signs: &[
            "Las puntas y los bordes de las hojas se vuelven marrones y secos",
            "Suele verse primero en las hojas más viejas",
            "A veces rodeados de un halo amarillo",
        ],
        causes: &[
            "Aire seco de calefacción o humedad demasiado baja",
            "Sensibilidad al flúor o al cloro del agua del grifo",
            "Riego irregular o exceso de sales de abono en el sustrato",
        ],
        actions: &[
            "Recortar las puntas afectadas con tijeras limpias",
            "Mantener el sustrato uniformemente húmedo sin encharcarlo",
            "En especies sensibles, cambiar a agua filtrada o reposada",
        ],
        prevention: &[
            "Mantener la planta lejos de radiadores y corrientes de aire",
            "Dosificar el abono con moderación y hacer una pausa en invierno",
        ],
    },
    Text {
        title: "Hojas marchitas",
        signs: &[
            "Las hojas cuelgan lacias y los tallos se ven blandos",
            "El sustrato está o completamente seco o empapado",
            "Después de regar, la planta no siempre se recupera",
        ],
        causes: &[
            "Sequía prolongada",
            "Daños en las raíces por humedad persistente",
            "Acumulación de calor o sol directo del mediodía",
        ],
        actions: &[
            "Comprobar el sustrato y regar a fondo si está seco",
            "Si el sustrato está mojado, sacar la planta de la maceta de adorno y dejar escurrir",
            "Colocar la planta temporalmente en un lugar más sombreado y ventilado",
        ],
        prevention: &[
            "Adaptar el riego al tamaño de la maceta, la ubicación y la estación",
            "Mantener libre el agujero de drenaje y retirar el agua sobrante",
        ],
    },
    Text {
        title: "Podredumbre radicular y encharcamiento",
        signs: &[
            "El sustrato huele a moho y las raíces son marrones, blandas o viscosas",
            "Las hojas se marchitan aunque el sustrato esté húmedo",
            "La base del tallo se ve oscura y blanda",
        ],
        causes: &[
            "Sustrato siempre mojado y falta de drenaje",
            "Maceta sin agujero de drenaje o demasiado grande",
            "Agua fría con temperaturas bajas",
        ],
        actions: &[
            "Desenterrar la planta y cortar las raíces blandas y marrones",
            "Plantar las raíces sanas en un sustrato fresco y permeable",
            "Regar con cuidado los días siguientes y no abonar",
        ],
        prevention: &[
            "Regar solo cuando el sustrato también esté seco en profundidad",
            "Usar macetas con agujero de drenaje y sustrato aireado",
        ],
    },
    Text {
        title: "Ácaros (araña roja)",
        signs: &[
            "Telarañas finas en el envés de las hojas y en las puntas de los brotes",
            "Puntos claros, más tarde decoloración gris o pardo amarillenta",
            "La infestación aumenta con aire seco y cálido",
        ],
        causes: &[
            "Aire seco y ubicaciones cálidas",
            "Introducción con plantas nuevas",
            "Plantas debilitadas por errores de cuidado",
        ],
        actions: &[
            "Aislar la planta y aclarar a fondo el envés de las hojas con agua",
            "Retirar las hojas afectadas",
            "En infestaciones fuertes, usar un producto autorizado contra ácaros",
        ],
        prevention: &[
            "Aumentar la humedad y no dejar que la planta se seque demasiado",
            "Poner en cuarentena y revisar las plantas nuevas antes de colocarlas",
        ],
    },
    Text {
        title: "Mosquitos del sustrato",
        signs: &[
            "Pequeños mosquitos oscuros revolotean sobre el sustrato",
            "Larvas blancas y finas en el sustrato húmedo",
            "La planta se debilita y las raíces pueden dañarse",
        ],
        causes: &[
            "Sustrato siempre húmedo y abono orgánico",
            "Humedad en la maceta de adorno o en el plato",
            "Introducción con sustrato contaminado",
        ],
        actions: &[
            "Dejar secar la superficie y colocar trampas adhesivas amarillas",
            "Trasplantar la planta afectada o retirar la capa superior del sustrato",
            "Si hace falta, usar fauna útil como ácaros depredadores o nematodos",
        ],
        prevention: &[
            "Dejar secar el sustrato entre riegos",
            "Vaciar regularmente la maceta de adorno y el plato",
        ],
    },
    Text {
        title: "Cochinillas harinosas",
        signs: &[
            "Grumos blancos algodonosos en las axilas de las hojas y en los tallos",
            "Melaza pegajosa en las hojas",
            "El crecimiento se detiene y las hojas se decoloran",
        ],
        causes: &[
            "Introducción con plantas nuevas o flores cortadas",
            "Buenas condiciones en habitaciones cálidas y resguardadas",
            "Revisiones irregulares hacen que la infestación temprana pase desapercibida",
        ],
        actions: &[
            "Retirar con cuidado las zonas afectadas con un bastoncillo y un poco de alcohol",
            "Aclarar la planta a fondo con agua tibia",
            "En infestaciones fuertes, usar productos fitosanitarios o fauna útil",
        ],
        prevention: &[
            "Aislar las plantas nuevas y observarlas durante varias semanas",
            "Revisar especialmente las axilas de las hojas",
        ],
    },
    Text {
        title: "Cochinillas (escudos)",
        signs: &[
            "Escudos marrones o claros bien fijados en tallos y hojas",
            "Superficie de las hojas pegajosa y capa negruzca",
            "Las hojas amarillean y caen",
        ],
        causes: &[
            "Introducción con plantas nuevas",
            "Ubicaciones cálidas y resguardadas",
            "Largo periodo de reproducción sin revisión",
        ],
        actions: &[
            "Retirar los escudos con un paño suave o un cepillo de dientes",
            "Podar las hojas y brotes afectados",
            "En infestaciones fuertes, usar productos fitosanitarios o fauna útil",
        ],
        prevention: &[
            "Revisar las plantas con regularidad para detectar hojas pegajosas",
            "Aislar las plantas nuevas antes de agruparlas",
        ],
    },
    Text {
        title: "Trips",
        signs: &[
            "Manchas plateadas y rayadas en hojas y flores",
            "Pequeños insectos alargados o puntos negros de excrementos",
            "Las hojas y flores se deforman",
        ],
        causes: &[
            "Aire seco y cálido y ubicaciones resguardadas",
            "Introducción con plantas nuevas o flores",
            "Infestación inadvertida en las axilas de las hojas",
        ],
        actions: &[
            "Aislar la planta y cortar las hojas o flores afectadas",
            "Aclarar el envés de las hojas con agua",
            "En infestaciones fuertes, usar un producto autorizado o fauna útil",
        ],
        prevention: &[
            "Mejorar la humedad y revisar bien las plantas",
            "Observar las plantas nuevas antes de colocarlas",
        ],
    },
    Text {
        title: "Pulgones",
        signs: &[
            "Pulgones verdes, claros o negros en puntas de brotes y envés de hojas",
            "Melaza pegajosa y visita de hormigas",
            "Las hojas jóvenes están rizadas o atrofiadas",
        ],
        causes: &[
            "Crecimiento tierno y rico en nutrientes",
            "Introducción desde el exterior o con plantas nuevas",
            "Falta de depredadores naturales en interiores",
        ],
        actions: &[
            "Aclarar la infestación con un chorro de agua fuerte",
            "Cortar las puntas de brotes muy afectadas",
            "En infestaciones fuertes, usar productos fitosanitarios o fauna útil",
        ],
        prevention: &[
            "No abonar las plantas en exceso",
            "Revisar con regularidad las plantas nuevas y las de la ventana",
        ],
    },
    Text {
        title: "Quemadura solar",
        signs: &[
            "Manchas repentinas pálidas, blanquecinas o marrones en el lado del sol",
            "Suelen ser secas y de bordes bien definidos",
            "Afectan sobre todo a hojas jóvenes o recién trasladadas",
        ],
        causes: &[
            "Cambio repentino de sombra a sol directo del mediodía",
            "Tejido joven tras el brote o el trasplante",
            "Acumulación de calor detrás del cristal",
        ],
        actions: &[
            "Retirar la planta del sol directo de inmediato",
            "Quitar las hojas dañadas solo si se pudren o estorban",
            "Tras el cambio, acostumbrar la planta poco a poco a más luz",
        ],
        prevention: &[
            "Cambiar de ubicación de forma gradual durante varios días",
            "No colocar especies de sombra detrás de cristales orientados al sur",
        ],
    },
    Text {
        title: "Exceso de abono",
        signs: &[
            "Costras blancas o anillos de sal en el sustrato y el borde de la maceta",
            "Los bordes de las hojas se queman o las hojas se marchitan pese a la humedad",
            "Raíces quemadas o atrofiadas",
        ],
        causes: &[
            "Abonado demasiado frecuente o con dosis demasiado alta",
            "Abonar en invierno o con la planta en reposo",
            "Restos de abono en el sustrato sin aclarar",
        ],
        actions: &[
            "Aclarar a fondo con agua limpia el sustrato abonado recientemente",
            "Si el daño es fuerte, trasplantar y retirar parte del sustrato viejo",
            "Dejar de abonar temporalmente",
        ],
        prevention: &[
            "Dosificar el abono solo en la época de crecimiento y según el envase",
            "Respetar el intervalo de riego antes del siguiente abonado",
        ],
    },
    Text {
        title: "Deficiencia de nutrientes",
        signs: &[
            "Las hojas se ven pálidas en general y la planta crece débilmente",
            "Las hojas viejas o jóvenes se decoloran de forma distinta según el nutriente",
            "Apenas hay brotes nuevos durante un periodo largo",
        ],
        causes: &[
            "Abonado demasiado escaso o sustrato agotado",
            "pH incorrecto que bloquea los nutrientes",
            "Daños en las raíces que impiden la absorción",
        ],
        actions: &[
            "Comprobar la fase de crecimiento y la última fecha de abonado",
            "Empezar con un abono completo en dosis baja según el envase",
            "Si se sospecha daño radicular, revisar primero las raíces",
        ],
        prevention: &[
            "Usar un plan de abonado adecuado durante la época de crecimiento",
            "Revisar el sustrato con regularidad y renovarlo a tiempo",
        ],
    },
    Text {
        title: "Tallos largos y finos",
        signs: &[
            "Grandes espacios entre hojas, los tallos se vuelven finos y largos",
            "La planta se inclina hacia una ventana luminosa",
            "Flores y hojas se quedan pequeñas",
        ],
        causes: &[
            "Poca luz, sobre todo en invierno",
            "Ubicación demasiado cálida sin suficiente luminosidad",
            "Demasiado abono en relación con la luz",
        ],
        actions: &[
            "Elegir un lugar más luminoso o usar una lámpara para plantas",
            "Podar los tallos que se han alargado",
            "Favorecer un crecimiento compacto y sacar esquejes de repuesto",
        ],
        prevention: &[
            "Girar la planta con regularidad y darle suficiente luz",
            "Ajustar el abonado a la luz y a la fase de crecimiento",
        ],
    },
    Text {
        title: "Caída de hojas",
        signs: &[
            "Muchas hojas caen en poco tiempo",
            "A menudo primero hojas verdes, a veces con una zona amarilla en el peciolo",
            "En algunas especies, de repente tras un cambio de ubicación",
        ],
        causes: &[
            "Cambio repentino de luz, temperatura o corrientes de aire",
            "Humedad muy variable o estrés por sequía",
            "Adaptación a un nuevo lugar tras la compra",
        ],
        actions: &[
            "Estabilizar la ubicación y evitar corrientes de aire y radiadores",
            "Mantener el sustrato uniformemente húmedo, sin inundarlo",
            "Observar la planta y volver a abonar solo tras la recuperación",
        ],
        prevention: &[
            "Evitar cambios de ubicación, sobre todo durante el crecimiento",
            "Fijarse en condiciones estables al comprar",
        ],
    },
    Text {
        title: "Caída de capullos",
        signs: &[
            "Los capullos florales se vuelven amarillos o marrones y caen",
            "Incluso los capullos pequeños se secan antes de abrirse",
            "Las hojas pueden colgar al mismo tiempo",
        ],
        causes: &[
            "Sequía o encharcamiento durante la formación de capullos",
            "Cambio repentino de luz o temperatura",
            "Humedad demasiado baja o corrientes de aire",
        ],
        actions: &[
            "Mantener la ubicación estable y regar de forma uniforme",
            "Alejar el aire seco de los radiadores y las corrientes de aire",
            "No cambiar de ubicación antes de la floración",
        ],
        prevention: &[
            "Durante la formación de capullos, prestar especial atención a condiciones estables",
            "Comprobar la necesidad de agua en el sustrato en vez de regar por calendario",
        ],
    },
];

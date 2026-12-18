use super::Text;

pub const DISCLAIMER: &str = "Mga gabay para sa sariling paghusga, hindi ito remote diagnosis. Para sa malala o malabong problema, magtanong sa nursery o sa eksperto sa halaman.";

pub const TEXTS: &[Text] = &[
    Text {
        title: "Dilaw na dahon",
        signs: &[
            "Pantay na naninilaw ang mas lumang mga dahon sa ibaba",
            "Nananatiling berde o maputla ang mga batang dahon",
            "Kapag basa ang lupa, naluluntoy din o nalalaglag ang mga dahon",
        ],
        causes: &[
            "Sobrang tubig at siksik na lupang laging basa",
            "Kakulangan ng sustansya o maling ritmo ng pagpapataba",
            "Kulang sa liwanag, lalo na sa taglamig",
        ],
        actions: &[
            "Suriin ang lupa gamit ang daliri bago magdilig at magdilig lamang kapag tuyo na",
            "Tingnan ang ilalim ng dahon kung may peste",
            "Alisin ang dilaw na dahon at iayon ang pagpapataba sa panahon ng paglaki",
        ],
        prevention: &[
            "Gumamit ng paso na may butas sa ilalim at matubig na substrate",
            "Pumili ng maliwanag na lugar na may hindi direktang liwanag",
        ],
    },
    Text {
        title: "Kayumangging dulo ng dahon",
        signs: &[
            "Natutuyo at nagiging kayumanggi ang dulo at gilid ng dahon",
            "Kadalasan unang makikita sa pinakamatandang dahon",
            "Minsan may dilaw na paligid ang kayumangging bahagi",
        ],
        causes: &[
            "Tuyong hangin mula sa heater o masyadong mababang halumigmig",
            "Pagkasensitibo sa fluoride o chlorine sa tubig ng gripo",
            "Hindi pantay na pagdilig o sobrang asin ng pataba sa substrate",
        ],
        actions: &[
            "Gupitin ang apektadong dulo gamit ang malinis na gunting",
            "Panatilihing pantay ang halumigmig ng lupa nang walang nakatenggang tubig",
            "Para sa sensitibong halaman, gumamit ng filtrated o pinatandaang tubig",
        ],
        prevention: &[
            "Ilayo ang halaman sa heater at draft",
            "Magpataba nang kaunti at tumigil sa taglamig",
        ],
    },
    Text {
        title: "Naluluntoy na dahon",
        signs: &[
            "Nakalaylay ang mga dahon at malambot ang mga tangkay",
            "Ang lupa ay tuyong-tuyo o basang-basa",
            "Pagkatapos diligan, hindi laging nakakarecover ang halaman",
        ],
        causes: &[
            "Masyadong matagal na tuyo",
            "Pinsala sa ugat dahil sa laging basa",
            "Pag-iipon ng init o direktang sikat ng araw sa tanghali",
        ],
        actions: &[
            "Suriin ang lupa at diligan nang mabuti kung tuyo",
            "Kung basa ang lupa, agad ilabas ang halaman sa cachepot at patuyuin",
            "Ilipat pansamantala ang halaman sa mas maikling lugar na mahangin",
        ],
        prevention: &[
            "Iayon ang pagdilig sa laki ng paso, lugar at panahon",
            "Panatilihing bukas ang butas ng drainage at alisin ang sobrang tubig",
        ],
    },
    Text {
        title: "Bulok ng ugat at sobrang tubig",
        signs: &[
            "Amoy amag ang lupa at kayumanggi, malambot o malagkit ang ugat",
            "Naluluntoy ang dahon kahit basa ang lupa",
            "Maitim at malambot ang base ng tangkay",
        ],
        causes: &[
            "Laging basang lupa at walang drainage",
            "Pasong walang butas sa ilalim o masyadong malaki",
            "Malamig na tubig sa mababang temperatura",
        ],
        actions: &[
            "Alisin ang halaman sa paso at gupitin ang malambot at kayumangging ugat",
            "Itanim ang malusog na ugat sa sariwa at matubig na substrate",
            "Magdilig nang maingat sa mga sumunod na araw at huwag magpataba",
        ],
        prevention: &[
            "Magdilig lamang kapag tuyo na rin ang lupa sa ilalim",
            "Gumamit ng paso na may butas sa ilalim at mahangin na substrate",
        ],
    },
    Text {
        title: "Spider mites (mga hanip na gagamba)",
        signs: &[
            "Maninipis na sapot sa ilalim ng dahon at dulo ng usbong",
            "Maputlang batik, pagkatapos kulay abo o dilaw-kayumanggi",
            "Lumalala ang peste sa tuyo at mainit na hangin",
        ],
        causes: &[
            "Tuyong hangin at mainit na lugar",
            "Nadala ng bagong halaman",
            "Humihinang halaman dahil sa maling pag-aalaga",
        ],
        actions: &[
            "Ihiwalay ang halaman at banlawan nang mabuti ng tubig ang ilalim ng dahon",
            "Alisin ang mga apektadong dahon",
            "Sa matinding peste, gumamit ng aprubadong gamot laban sa spider mites",
        ],
        prevention: &[
            "Taasan ang halumigmig at huwag hayaang masyadong matuyo ang halaman",
            "I-karantina at suriin ang bagong halaman bago ilagay",
        ],
    },
    Text {
        title: "Fungus gnats (mga langaw sa lupa)",
        signs: &[
            "Maliliit at maitim na langaw na lumilipad sa ibabaw ng lupa",
            "Puti at maninipis na uod sa basang lupa",
            "Humihinto ang paglaki at maaaring masira ang ugat",
        ],
        causes: &[
            "Laging basang lupa at organikong pataba",
            "Halumigmig sa cachepot o saplat",
            "Nadala ng kontaminadong lupa",
        ],
        actions: &[
            "Payaang matuyo ang ibabaw ng lupa at maglagay ng dilaw na sticky trap",
            "Ilipat sa bagong paso ang apektadong halaman o alisin ang ibabaw na lupa",
            "Kung kailangan, gumamit ng mabubuting organismo tulad ng predatory mites o nematodes",
        ],
        prevention: &[
            "Payaang matuyo ang lupa sa pagitan ng pagdilig",
            "Regular na ibuhos ang tubig sa cachepot at saplat",
        ],
    },
    Text {
        title: "Mealybugs (malagkit na kuto)",
        signs: &[
            "Puti at parang bulak na bukol sa singit ng dahon at tangkay",
            "Malagkit na honeydew sa mga dahon",
            "Humihinto ang paglaki at nagbabago ang kulay ng dahon",
        ],
        causes: &[
            "Nadala ng bagong halaman o bulaklak na pinitas",
            "Magandang kondisyon sa mainit at protektadong silid",
            "Hindi regular na pagsusuri kaya madaling makaligtaan ang maagang peste",
        ],
        actions: &[
            "Maingat na punasan ang apektadong bahagi gamit ang cotton swab at kaunting alkohol",
            "Banlawan nang mabuti ang halaman ng maligamgam na tubig",
            "Sa matinding peste, gumamit ng pantaboy sa peste o mabubuting organismo",
        ],
        prevention: &[
            "Ihiwalay ang bagong halaman at obserbahan nang ilang linggo",
            "Sadyang suriin ang singit ng dahon",
        ],
    },
    Text {
        title: "Scale insects (mga kaliskis na insekto)",
        signs: &[
            "Kayumanggi o maputlang kaliskis na mahigpit na nakadikit sa tangkay at dahon",
            "Malagkit ang ibabaw ng dahon at may itim na balot",
            "Naninilaw at nalalaglag ang mga dahon",
        ],
        causes: &[
            "Nadala ng bagong halaman",
            "Protektado at mainit na lugar",
            "Mahabang panahon ng pagdami nang walang pagsusuri",
        ],
        actions: &[
            "Alisin ang kaliskis gamit ang malambot na tela o toothbrush",
            "Gupitin ang apektadong dahon at usbong",
            "Sa matinding peste, gumamit ng pantaboy sa peste o mabubuting organismo",
        ],
        prevention: &[
            "Regular na suriin ang halaman kung malagkit ang dahon",
            "Ihiwalay ang bagong halaman bago pagsama-samahin",
        ],
    },
    Text {
        title: "Thrips (maliliit na insekto)",
        signs: &[
            "Pilak at guhit-guhit na batik sa dahon at bulaklak",
            "Maliliit at pahaba na insekto o maitim na dumi",
            "Nagbabago ang hugis ng dahon at bulaklak",
        ],
        causes: &[
            "Tuyo at mainit na hangin at protektadong lugar",
            "Nadala ng bagong halaman o bulaklak",
            "Hindi napansing peste sa singit ng dahon",
        ],
        actions: &[
            "Ihiwalay ang halaman at gupitin ang apektadong dahon o bulaklak",
            "Banlawan ng tubig ang ilalim ng dahon",
            "Sa matinding peste, gumamit ng aprubadong gamot o mabubuting organismo",
        ],
        prevention: &[
            "Pagbutihin ang halumigmig at maingat na suriin ang halaman",
            "Obserbahan ang bagong halaman bago ilagay",
        ],
    },
    Text {
        title: "Aphids (mga dapulak)",
        signs: &[
            "Berde, maputla o itim na dapulak sa dulo ng usbong at ilalim ng dahon",
            "Malagkit na honeydew at pagbisita ng langgam",
            "Kulot o hindi maayos ang paglaki ng batang dahon",
        ],
        causes: &[
            "Malusog at malambot na paglaki dahil sa maraming sustansya",
            "Nadala mula sa labas o ng bagong halaman",
            "Kulang ang natural na kaaway sa loob ng bahay",
        ],
        actions: &[
            "Banlawan ang peste gamit ang malakas na tubig",
            "Gupitin ang matinding apektadong dulo ng usbong",
            "Sa matinding peste, gumamit ng pantaboy sa peste o mabubuting organismo",
        ],
        prevention: &[
            "Huwag masyadong magpataba sa halaman",
            "Regular na suriin ang bagong halaman at halaman sa bintana",
        ],
    },
    Text {
        title: "Paso sa araw",
        signs: &[
            "Biglang maputla, pumuti o kayumangging batik sa bahaging nasisikatan",
            "Kadalasang tuyo at malinaw ang hangganan ng batik",
            "Kadalasang apektado ang batang dahon o bagong inilipat",
        ],
        causes: &[
            "Biglang paglipat mula sa lilim patungo sa direktang sikat ng araw sa tanghali",
            "Batang tisyu pagkatapos ng usbong o paglilipat ng paso",
            "Pag-iipon ng init sa likod ng salamin",
        ],
        actions: &[
            "Agad ilayo ang halaman sa direktang sikat ng araw",
            "Alisin lamang ang nasirang dahon kung nabubulok o nakasagabal",
            "Pagkatapos ilipat, dahan-dahang sanayin ang halaman sa mas maliwanag na lugar",
        ],
        prevention: &[
            "Gawin ang paglipat ng lugar nang unti-unti sa loob ng ilang araw",
            "Huwag ilagay ang publikong mahilig sa lilim sa likod ng salamin sa timog",
        ],
    },
    Text {
        title: "Sobrang pataba",
        signs: &[
            "Putting crust o singsing ng asin sa lupa at gilid ng paso",
            "Nasusunog ang gilid ng dahon o naluluntoy ito kahit basang lupa",
            "Nasunog o hindi umusbong na ugat",
        ],
        causes: &[
            "Masyadong madalas o masyadong mataas na dosis ng pataba",
            "Pagpapataba sa taglamig o habang nagpapahinga ang halaman",
            "Naiwang pataba sa substrate na hindi na-flush",
        ],
        actions: &[
            "Flush nang mabuti ng malinis na tubig ang lupa na kamakailan lang pinataba",
            "Kung matindi ang pinsala, ilipat sa paso at alisin ang bahagi ng lumang lupa",
            "Tumigil muna sa pagpapataba",
        ],
        prevention: &[
            "Magpataba lamang sa panahon ng paglaki at ayon sa nakasulat sa pakete",
            "Sundin ang pagitan ng pagdilig bago ang susunod na pataba",
        ],
    },
    Text {
        title: "Kakulangan ng sustansya",
        signs: &[
            "Maputla ang buong dahon at mahina ang paglaki ng halaman",
            "Nagbabago ang kulay ng matanda o batang dahon depende sa kulang na sustansya",
            "Halos walang bagong usbong sa mahabang panahon",
        ],
        causes: &[
            "Bihirang pagpapataba o naubos na substrate",
            "Maling pH na pumipigil sa sustansya",
            "Pinsala sa ugat na pumipigil sa pagsipsip",
        ],
        actions: &[
            "Suriin ang panahon ng paglaki at huling petsa ng pagpapataba",
            "Magsimula sa mahinang dosis ng kumpletong pataba ayon sa pakete",
            "Kung pinaghihinalaan ang pinsala sa ugat, suriin muna ang ugat",
        ],
        prevention: &[
            "Gumamit ng angkop na plano ng pagpapataba sa panahon ng paglaki",
            "Regular na suriin ang substrate at palitan ito sa tamang panahon",
        ],
    },
    Text {
        title: "Mahaba at manipis na sanga",
        signs: &[
            "Malaki ang pagitan ng mga dahon, nagiging manipis at mahaba ang sanga",
            "Lumihis ang halaman patungo sa maliwanag na bintana",
            "Maliit ang natitira sa bulaklak at dahon",
        ],
        causes: &[
            "Kulang sa liwanag, lalo na sa taglamig",
            "Masyadong mainit ang lugar na walang sapat na liwanag",
            "Sobrang pataba kumpara sa liwanag",
        ],
        actions: &[
            "Pumili ng mas maliwanag na lugar o gumamit ng grow light",
            "Gupitin ang mga sanga na humaba na",
            "Hikayatin ang masiksik na paglaki at kumuha ng cutting bilang kapalit",
        ],
        prevention: &[
            "Regular na paikutin ang halaman at bigyan ng sapat na liwanag",
            "Iayon ang pagpapataba sa liwanag at panahon ng paglaki",
        ],
    },
    Text {
        title: "Paglaglag ng dahon",
        signs: &[
            "Maraming dahon ang nalalaglag sa maikling panahon",
            "Kadalasan berde muna ang dahon, minsan may dilaw na bahagi sa tangkay",
            "Sa ilang uri, biglaan pagkatapos lumipat ng lugar",
        ],
        causes: &[
            "Biglang pagbabago ng liwanag, temperatura o draft",
            "Lubhang nagbabagong halumigmig o stress sa tagtuyot",
            "Pag-adjust sa bagong lugar pagkatapos bilhin",
        ],
        actions: &[
            "Patatagin ang lugar at iwasan ang draft at paglapit sa heater",
            "Panatilihing pantay ang halumigmig ng lupa, huwag bahain",
            "Obserbahan ang halaman at magpataba lamang muli pagkatapos makarecover",
        ],
        prevention: &[
            "Iwasan ang paglilipat ng lugar, lalo na sa panahon ng paglaki",
            "Tingnan ang pantay na kondisyon kapag bibili",
        ],
    },
    Text {
        title: "Paglaglag ng usbong",
        signs: &[
            "Naninilaw o nagiging kayumanggi ang usbong ng bulaklak at nalalaglag",
            "Kahit maliliit na usbong ay natutuyo bago bumuka",
            "Maaaring sabay na nakalaylay ang mga dahon",
        ],
        causes: &[
            "Tuyo o sobrang tubig habang bumubuo ang usbong",
            "Biglang pagbabago ng liwanag o temperatura",
            "Masyadong mababang halumigmig o draft",
        ],
        actions: &[
            "Panatilihing stable ang lugar at magdilig nang pantay",
            "Ilayo ang tuyong hangin mula sa heater at draft",
            "Walang paglilipat ng lugar bago mamukadkad",
        ],
        prevention: &[
            "Sa panahon ng pagbuo ng usbong, bigyang-pansin ang stable na kondisyon",
            "Suriin ang lupa para sa pangangailangan ng tubig sa halip na magdilig ayon sa kalendaryo",
        ],
    },
];

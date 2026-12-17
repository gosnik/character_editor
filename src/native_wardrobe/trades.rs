//! Layered shirts and the separates paired with them in the wardrobe.
use super::*;

pub(crate) struct Design {
    pub id: &'static str,
    label: &'static str,
    pub block: &'static str,
    fabric: &'static str,
    outer: &'static str,
    shirt: &'static str,
    pub trim: &'static str,
    bottom: &'static str,
    name: &'static str,
}

#[rustfmt::skip]
const CUTS: &[Design] = &[
    Design{id:"pastry_apron",label:"Patisserie bib",block:"uniform_shirt",fabric:"linen",outer:"#fff0d8",shirt:"#cc7874",trim:"#a63146",bottom:"pastry_skirt",name:"Patisserie"},
    Design{id:"florist_apron",label:"Florist pinny",block:"prison_top",fabric:"workwear",outer:"#bd8754",shirt:"#237372",trim:"#f9d982",bottom:"market_skirt",name:"Flower market"},
    Design{id:"cafe_apron",label:"Cafe pinafore",block:"uniform_shirt_long",fabric:"linen",outer:"#fff1d2",shirt:"#273b55",trim:"#ae453e",bottom:"cafe_skirt",name:"Tea room"},
    Design{id:"forge_apron",label:"Smith apron",block:"prison_top",fabric:"workwear",outer:"#73432c",shirt:"#c69c72",trim:"#f9c269",bottom:"forge_pants",name:"Blacksmith"},
    Design{id:"inn_apron",label:"Innkeeper leather bib",block:"prison_top",fabric:"workwear",outer:"#3b2118",shirt:"#fff5df",trim:"#d6ad52",bottom:"forge_pants",name:"Innkeeper"},
    Design{id:"bakery_apron",label:"Baker flour-stripe bib",block:"uniform_shirt",fabric:"linen",outer:"#e7d4b3",shirt:"#526f79",trim:"#b8893e",bottom:"kitchen_pants",name:"Bakery"},
    Design{id:"chef_jacket",label:"Chef whites",block:"uniform_shirt_long",fabric:"linen",outer:"#fff1d9",shirt:"#fff1d9",trim:"#b22d32",bottom:"kitchen_pants",name:"Head chef"},
    Design{id:"steward_jacket",label:"Steward tunic",block:"prison_top",fabric:"suiting",outer:"#842c41",shirt:"#842c41",trim:"#f4c469",bottom:"station_pants",name:"Hotel steward"},
    Design{id:"patrol_shirt",label:"Patrol blues",block:"uniform_shirt",fabric:"suiting",outer:"#27405a",shirt:"#27405a",trim:"#f8bf53",bottom:"station_pants",name:"Town patrol"},
    Design{id:"signal_shirt",label:"Signal vest",block:"uniform_shirt_long",fabric:"workwear",outer:"#e67427",shirt:"#24415a",trim:"#ffeb92",bottom:"mill_pants",name:"Signal crew"},
    Design{id:"watch_vest",label:"Watch waistcoat",block:"prison_top",fabric:"suiting",outer:"#59382e",shirt:"#f5edda",trim:"#eabe79",bottom:"ledger_pants",name:"Shopkeeper"},
    Design{id:"porter_vest",label:"Porter waistcoat",block:"prison_top",fabric:"linen",outer:"#ac8050",shirt:"#bfd7e4",trim:"#603821",bottom:"mill_pants",name:"Railway porter"},
    Design{id:"supper_vest",label:"Supper club vest",block:"prison_top",fabric:"linen",outer:"#d6a16a",shirt:"#fff1de",trim:"#64352c",bottom:"dance_slacks",name:"Dance hall"},
    Design{id:"cable_vest",label:"Cable slipover",block:"prison_top",fabric:"knit",outer:"#e5b980",shirt:"#fff7ed",trim:"#81362b",bottom:"pleat_pants",name:"Town clerk"},
    Design{id:"workshop_vest",label:"Workshop slipover",block:"camp_shirt",fabric:"knit",outer:"#486456",shirt:"#355984",trim:"#263d38",bottom:"country_slacks",name:"Design office"},
    Design{id:"golf_vest",label:"Argyle slipover",block:"uniform_shirt_long",fabric:"knit",outer:"#24364e",shirt:"#f6e5cd",trim:"#db8952",bottom:"plus_fours",name:"Sunday golf"},
    Design{id:"banker_vest",label:"Double breasted",block:"uniform_shirt_long",fabric:"pinstripe",outer:"#26384d",shirt:"#f5e6ca",trim:"#efbd6b",bottom:"ledger_pants",name:"City banker"},
    Design{id:"club_vest",label:"Club waistcoat",block:"uniform_shirt",fabric:"suiting",outer:"#bd905a",shirt:"#fff0d5",trim:"#784335",bottom:"pleat_pants",name:"Jazz club gent"},
    Design{id:"wayfinder_vest",label:"Wayfinder vest",block:"prison_top",fabric:"workwear",outer:"#354361",shirt:"#fff1d8",trim:"#794932",bottom:"utility_cargos",name:"Trail expedition"},
    Design{id:"ranger_vest",label:"Ranger vest",block:"prison_top",fabric:"workwear",outer:"#825331",shirt:"#4f7589",trim:"#efc480",bottom:"ranch_jeans",name:"Field ranger"},
    Design{id:"fairisle_vest",label:"Fair Isle vest",block:"uniform_shirt_long",fabric:"knit",outer:"#3e6f74",shirt:"#f0dcb7",trim:"#efb667",bottom:"pleat_pants",name:"Winter library"},
    Design{id:"orange_puffer_vest",label:"Clementine puffer",block:"uniform_shirt_long",fabric:"solid",outer:"#f28535",shirt:"#285478",trim:"#ffe6a4",bottom:"forge_pants",name:"School run"},
    Design{id:"alpine_puffer_vest",label:"Alpine chevron",block:"uniform_shirt_long",fabric:"solid",outer:"#29426a",shirt:"#efe2cb",trim:"#f3ac47",bottom:"ranch_jeans",name:"Ski lodge"},
    Design{id:"orchard_puffer_vest",label:"Orchard quilt",block:"prison_top",fabric:"workwear",outer:"#607650",shirt:"#e3c895",trim:"#eeae68",bottom:"mill_pants",name:"Apple harvest"},
    Design{id:"tide_puffer_vest",label:"Tidepool gilet",block:"uniform_shirt",fabric:"linen",outer:"#228689",shirt:"#ffe1bb",trim:"#ff8261",bottom:"deck_shorts",name:"Coastal trek"},
    Design{id:"y_braces",label:"Y-back braces",block:"prison_top",fabric:"rib",outer:"#25334c",shirt:"#f6edda",trim:"#d5ae78",bottom:"mill_pants",name:"Press room"},
    Design{id:"cross_braces",label:"Cross-back braces",block:"uniform_shirt_long",fabric:"striped",outer:"#8a3032",shirt:"#eee2c3",trim:"#f1c983",bottom:"news_pants",name:"Paper round"},
    Design{id:"rail_bib",label:"Railway bib",block:"prison_top",fabric:"denim",outer:"#30547c",shirt:"#b04a40",trim:"#edb369",bottom:"rail_jeans",name:"Farm overalls"},
    Design{id:"garden_bib",label:"Garden bib",block:"uniform_shirt",fabric:"workwear",outer:"#455846",shirt:"#f7eed4",trim:"#e5c089",bottom:"garden_pants",name:"Garden overalls"},
    Design{id:"paint_bib",label:"Painter bib",block:"uniform_shirt_long",fabric:"linen",outer:"#d7bf94",shirt:"#416486",trim:"#635346",bottom:"paint_pants",name:"Painter overalls"},
    Design{id:"beach_bib",label:"Summer bib",block:"uniform_shirt",fabric:"denim",outer:"#527ca0",shirt:"#e8bc5e",trim:"#ffe6bb",bottom:"deck_shorts",name:"Summer shortalls"},
];

pub(crate) fn design(id: &str) -> Option<&'static Design> {
    CUTS.iter().find(|c| c.id == id)
}

pub(crate) const SHIRT_CUTS: &[&str] = &["short", "rolled", "long", "camp"];
pub(crate) const SHIRT_PATTERNS: &[&str] = &[
    "solid", "linen", "plaid", "gingham", "windowpane", "tartan", "sprig", "sunburst",
];

impl Design {
    pub(crate) fn interchangeable(&self) -> bool {
        self.id.ends_with("_bib") || self.id.ends_with("_apron") || self.id.ends_with("_braces")
            || self.id.ends_with("_vest")
    }

    fn default_cut(&self) -> &str {
        match self.block {
            "camp_shirt" => "camp",
            "prison_top" => "rolled",
            "uniform_shirt_long" => "long",
            _ => "short",
        }
    }

    pub(super) fn camp_collar(&self, style: &Value) -> bool {
        self.interchangeable() && style["shirtCut"].as_str().unwrap_or(self.default_cut()) == "camp"
    }

    pub(crate) fn shirt_block(&self, style: &Value) -> &'static str {
        if !self.interchangeable() {
            return self.block;
        }
        // The original camp body uses blended surface anchors, unlike the
        // one-to-one shirt returns. Pair its collar with the short fitted body
        // so edge fitting cannot collapse neighbours onto their first anchor.
        match style["shirtCut"].as_str().unwrap_or(self.default_cut()) {
            "rolled" => "prison_top",
            "long" => "uniform_shirt_long",
            _ => "uniform_shirt",
        }
    }

    fn shirt_pattern(&self) -> &'static str {
        if self.id == "cable_vest" { return "windowpane"; }
        if matches!(self.id, "ranger_vest" | "rail_bib" | "fairisle_vest") { "plaid" } else { "linen" }
    }

    fn shirt_accent(&self) -> &'static str {
        if self.id == "rail_bib" { "#52282b" } else { "#263349" }
    }


    pub(crate) fn thickness(&self) -> f32 {
        if self.id.ends_with("_puffer_vest") { return 0.156; }
        if self.id.ends_with("_vest") || self.id.ends_with("_apron") { 0.046 } else { 0.032 }
    }
}

pub(super) fn uses_block(id: &str) -> bool {
    CUTS.iter().any(|c| c.block == id)
}

pub(crate) fn is_bottom(id: &str) -> bool {
    CUTS.iter().any(|c| c.bottom == id)
}

pub(super) fn register(schema: &mut Value) {
    for c in CUTS {
        let set = format!("set_{}", c.id);
        for (field, id, label) in [("top", c.id, c.label), ("outfit", &set, c.name)] {
            schema["fields"]
                .as_array_mut()
                .unwrap()
                .iter_mut()
                .find(|f| f["id"] == field)
                .unwrap()["choices"]
                .as_array_mut()
                .unwrap()
                .push(json!({"id":id,"name":label}));
        }
        let mut patterns = vec![c.fabric];
        for fabric in ["denim", "linen", "pinstripe", "knit", "solid"] {
            if !patterns.contains(&fabric) {
                patterns.push(fabric);
            }
        }
        let mut garment = json!({
            "id":c.id,"label":c.label,"slot":"top","color":c.outer,"color2":c.shirt,
            "patterns":patterns,"shirtLayer":true
        });
        if c.interchangeable() {
            garment["shirtCuts"] = json!(SHIRT_CUTS);
            garment["shirtCut"] = json!(c.default_cut());
            garment["shirtPatterns"] = json!(SHIRT_PATTERNS);
            garment["shirtPattern"] = json!(c.shirt_pattern());
            garment["shirtAccent"] = json!(c.shirt_accent());
        }
        schema["garments"].as_array_mut().unwrap().push(garment);
        let uniform = c.id.ends_with("_apron") || c.id.ends_with("_shirt") || c.id.ends_with("_jacket");
        schema["outfit_sets"].as_array_mut().unwrap().push(json!({
            "id":set,"label":c.name,"top":c.id,"bottom":c.bottom,"paired":true,"trade":true,"uniform":uniform
        }));
    }
}

// Use the fitted short, rolled and long sleeve blocks. Each visible cuff and
// collar retains its own topology, dye and bindings through export.
pub(super) fn cut(bake: &Bake, c: &Design, block: &str, camp: bool) -> Option<Vec<Template>> {
    let rolled = block == "prison_top";
    let count = if rolled { 3 } else { 1 };
    let mut parts = bake
        .parts
        .get(block)?
        .get(..count)?
        .to_vec();
    if camp {
        parts.push(bake.parts.get("camp_shirt")?.get(1)?.clone());
    }
    for (i, p) in parts.iter_mut().enumerate() {
        p.name = format!("{}_{i}", c.id);
        p.material = json!({"name":c.label,"color":c.outer,"doubleSided":true,"alpha":"opaque","roughness":0.86});
        if rolled && i == 2 {
            for [x, y, z] in &mut p.positions {
                *x *= 1.14;
                *y += 0.11;
                *z += (*z - 0.25) * 0.19;
            }
        }
    }
    Some(parts)
}

pub(super) fn shirt(c: &Design, m: &mut Value, style: &Value) {
    let outer = m["color"].clone();
    let shirt = m["color2"].clone();
    let weave = m["pattern"].clone();
    let overrides = c.interchangeable().then_some(style);
    let pattern = overrides.and_then(|s| s["shirtPattern"].as_str())
        .filter(|p| SHIRT_PATTERNS.contains(p)).unwrap_or_else(|| c.shirt_pattern());
    let accent = overrides.and_then(|s| s["shirtAccent"].as_str()).unwrap_or_else(|| c.shirt_accent());
    *m = json!({"name":c.label,"color":shirt,"color2":accent,
        "pattern":pattern,"outerDye":outer,"outerFabric":weave,
        "alpha":"opaque","doubleSided":true,"roughness":0.86});
}

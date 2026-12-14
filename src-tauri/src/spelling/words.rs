// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src-tauri/src/spelling/words.rs
//! The United States to Australian spelling table and the "ize" and "yze" rule for Echo Voice.

/// Every row of the Spelling table, United States form first, then the Australian form, in the table's order.
pub const US_TO_AU: [(&str, &str); 80] = [
    ("color", "colour"),
    ("colors", "colours"),
    ("colored", "coloured"),
    ("coloring", "colouring"),
    ("colorful", "colourful"),
    ("favor", "favour"),
    ("favors", "favours"),
    ("favorite", "favourite"),
    ("favorites", "favourites"),
    ("honor", "honour"),
    ("honors", "honours"),
    ("humor", "humour"),
    ("labor", "labour"),
    ("neighbor", "neighbour"),
    ("neighbors", "neighbours"),
    ("neighborhood", "neighbourhood"),
    ("behavior", "behaviour"),
    ("behaviors", "behaviours"),
    ("flavor", "flavour"),
    ("flavors", "flavours"),
    ("harbor", "harbour"),
    ("rumor", "rumour"),
    ("vapor", "vapour"),
    ("endeavor", "endeavour"),
    ("savior", "saviour"),
    ("armor", "armour"),
    ("odor", "odour"),
    ("center", "centre"),
    ("centers", "centres"),
    ("centered", "centred"),
    ("theater", "theatre"),
    ("theaters", "theatres"),
    ("liter", "litre"),
    ("liters", "litres"),
    ("fiber", "fibre"),
    ("somber", "sombre"),
    ("catalog", "catalogue"),
    ("catalogs", "catalogues"),
    ("dialog", "dialogue"),
    ("analog", "analogue"),
    ("defense", "defence"),
    ("defenses", "defences"),
    ("offense", "offence"),
    ("traveler", "traveller"),
    ("travelers", "travellers"),
    ("traveled", "travelled"),
    ("traveling", "travelling"),
    ("canceled", "cancelled"),
    ("canceling", "cancelling"),
    ("labeled", "labelled"),
    ("labeling", "labelling"),
    ("modeled", "modelled"),
    ("modeling", "modelling"),
    ("fueled", "fuelled"),
    ("jewelry", "jewellery"),
    ("gray", "grey"),
    ("aluminum", "aluminium"),
    ("mom", "mum"),
    ("moms", "mums"),
    ("pajamas", "pyjamas"),
    ("enroll", "enrol"),
    ("fulfill", "fulfil"),
    ("skillful", "skilful"),
    ("installment", "instalment"),
    ("judgment", "judgement"),
    ("acknowledgment", "acknowledgement"),
    ("aging", "ageing"),
    ("plow", "plough"),
    ("mold", "mould"),
    ("smolder", "smoulder"),
    ("maneuver", "manoeuvre"),
    ("pediatric", "paediatric"),
    ("pediatrician", "paediatrician"),
    ("anemia", "anaemia"),
    ("anesthetic", "anaesthetic"),
    ("esthetic", "aesthetic"),
    ("diarrhea", "diarrhoea"),
    ("cozy", "cosy"),
    ("artifact", "artefact"),
    ("artifacts", "artefacts"),
];

/// Words ending in "ize" or "yze" that are never changed by the "ize" and "yze" rule, in the list's order.
pub const IZE_KEPT: [&str; 23] = [
    "size",
    "sizes",
    "sized",
    "sizing",
    "resize",
    "resizes",
    "resized",
    "resizing",
    "downsize",
    "downsized",
    "oversize",
    "oversized",
    "seize",
    "seizes",
    "seized",
    "seizing",
    "prize",
    "prizes",
    "prized",
    "maize",
    "capsize",
    "capsized",
    "baize",
];

/// The Australian form of a lower-case word: the table's form, else the "ize" and "yze" rule unless the word is kept, else None.
pub fn australian_for(lower_word: &str) -> Option<String> {
    for (us, au) in US_TO_AU.iter() {
        if *us == lower_word {
            return Some((*au).to_string());
        }
    }
    if IZE_KEPT.iter().any(|kept| *kept == lower_word) {
        return None;
    }
    // CHOICE: the "ize" and "yze" rule turns a final "ize" into "ise" and a final "yze" into "yse".
    if lower_word.len() > 3 && lower_word.ends_with("ize") {
        let stem = &lower_word[..lower_word.len() - 3];
        return Some(format!("{}ise", stem));
    }
    if lower_word.len() > 3 && lower_word.ends_with("yze") {
        let stem = &lower_word[..lower_word.len() - 3];
        return Some(format!("{}yse", stem));
    }
    None
}

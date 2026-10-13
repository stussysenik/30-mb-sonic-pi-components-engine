use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::Utc;

use crate::materials::*;

#[derive(Debug, Deserialize)]
pub struct CustomizerRequest {
    pub garment_type: GarmentType,
    pub selections: Vec<MaterialSelection>,
}

#[derive(Debug, Deserialize)]
pub struct MaterialSelection {
    pub material_id: String,
    pub meters: f64,
    pub layer: String,
}

#[derive(Debug, Serialize)]
pub struct CustomizerResponse {
    pub output: GarmentOutput,
    pub sound_composition_full: String,
    pub breakdown: CostBreakdown,
}

#[derive(Debug, Serialize)]
pub struct CostBreakdown {
    pub materials_total: f64,
    pub construction_estimate: f64,
    pub sonic_premium: f64,
    pub total: f64,
}

pub fn build_output(
    req: CustomizerRequest,
    library: &[Material],
) -> Result<CustomizerResponse, String> {
    let mut materials = Vec::new();
    let mut total_price = 0.0;
    let mut total_weight = 0.0;
    let mut drape_sum = 0.0;
    let mut sheen_sum = 0.0;
    let mut breath_sum = 0.0;
    let mut weight_count = 0.0;
    let mut sound_lines = Vec::new();

    for sel in &req.selections {
        let mat = library
            .iter()
            .find(|m| m.id == sel.material_id)
            .ok_or(format!("Material {} not found", sel.material_id))?;

        let line_price = mat.price_per_meter * sel.meters;
        let line_weight = (mat.weight_gsm as f64) * sel.meters;

        total_price += line_price;
        total_weight += line_weight;
        drape_sum += mat.drape_coefficient * sel.meters;
        sheen_sum += mat.sheen * sel.meters;
        breath_sum += mat.breathability * sel.meters;
        weight_count += sel.meters;

        materials.push(SelectedMaterial {
            material_id: mat.id.clone(),
            material_name: mat.name.clone(),
            meters: sel.meters,
            layer: sel.layer.clone(),
        });

        let layer_mod = match sel.layer.as_str() {
            "outer" => 1.0,
            "lining" => 0.6,
            "accent" => 0.4,
            "trim" => 0.3,
            _ => 0.5,
        };

        sound_lines.push(format!(
            "# {} ({}) — {:.1}m\n{}",
            mat.name,
            sel.layer,
            sel.meters,
            mat.sound_ruby().replace('\n', &format!("\n"))
        ));

        let _ = layer_mod;
    }

    let composite_drape = if weight_count > 0.0 { drape_sum / weight_count } else { 0.0 };
    let composite_sheen = if weight_count > 0.0 { sheen_sum / weight_count } else { 0.0 };
    let composite_breath = if weight_count > 0.0 { breath_sum / weight_count } else { 0.0 };

    let construction = total_price * 1.8;
    let sonic_premium = 25.0;
    let total = total_price + construction + sonic_premium;

    let output_code = generate_output_code(&req.garment_type, &materials);

    let sound_composition_full = format!(
        r#"# Atelier Engine — Sonic Garment Composition
# Generated: {}
# Garment: {:?}
use_bpm 80

{}
"#,
        Utc::now().format("%Y-%m-%d %H:%M:%S UTC"),
        req.garment_type,
        sound_lines.join("\n\n")
    );

    let output = GarmentOutput {
        id: Uuid::new_v4().to_string(),
        created_at: Utc::now(),
        materials,
        total_price: total,
        total_weight,
        composite_drape,
        composite_sheen,
        composite_breathability: composite_breath,
        sound_composition: sound_composition_full.clone(),
        garment_type: req.garment_type,
        output_code,
    };

    Ok(CustomizerResponse {
        output,
        sound_composition_full,
        breakdown: CostBreakdown {
            materials_total: total_price,
            construction_estimate: construction,
            sonic_premium,
            total,
        },
    })
}

fn generate_output_code(garment: &GarmentType, materials: &[SelectedMaterial]) -> String {
    let prefix = match garment {
        GarmentType::Coat => "ATL-CO",
        GarmentType::Dress => "ATL-DR",
        GarmentType::Suit => "ATL-ST",
        GarmentType::Skirt => "ATL-SK",
        GarmentType::Blouse => "ATL-BL",
        GarmentType::Jacket => "ATL-JK",
        GarmentType::Trousers => "ATL-TR",
        GarmentType::Gown => "ATL-GN",
    };
    let mat_codes: Vec<String> = materials
        .iter()
        .map(|m| {
            m.material_id
                .split('-')
                .next()
                .unwrap_or("XX")
                .to_uppercase()
        })
        .collect();
    format!("{}-{}-{}", prefix, mat_codes.join("/"), Uuid::new_v4().to_string()[..6].to_uppercase())
}

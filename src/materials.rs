use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Material {
    pub id: String,
    pub name: String,
    pub category: MaterialCategory,
    pub composition: String,
    pub weight_gsm: u32,
    pub texture: Texture,
    pub color: String,
    pub color_hex: String,
    pub origin: String,
    pub price_per_meter: f64,
    pub sound_profile: SoundProfile,
    pub drape_coefficient: f64,   // 0.0 - 1.0
    pub sheen: f64,               // 0.0 - 1.0
    pub breathability: f64,       // 0.0 - 1.0
    pub pattern: Option<String>,
    pub image_emoji: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialCategory {
    Silk,
    Wool,
    Cotton,
    Linen,
    Leather,
    Synthetic,
    Denim,
    Velvet,
    Chiffon,
    Cashmere,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Texture {
    Smooth,
    Rough,
    Ribbed,
    Quilted,
    Embossed,
    Brushed,
    Woven,
    Knitted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundProfile {
    pub base_note: u8,        // MIDI note 0-127
    pub overtone: u8,         // MIDI note for harmonic
    pub synth_type: String,   // :beep, :saw, :sine, :blade, :hollow
    pub release: f64,         // release time in seconds
    pub cutoff: u8,           // filter cutoff
}

impl Material {
    pub fn sound_ruby(&self) -> String {
        format!(
            "use_synth :{}\nplay {:.0}, release: {:.2}, cutoff: {}\nuse_synth :{}\nplay {:.0}, release: {:.2}, cutoff: {}, amp: 0.3",
            self.sound_profile.synth_type,
            self.sound_profile.base_note,
            self.sound_profile.release,
            self.sound_profile.cutoff,
            self.sound_profile.synth_type,
            self.sound_profile.overtone,
            self.sound_profile.release * 1.5,
            self.sound_profile.cutoff
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GarmentOutput {
    pub id: String,
    pub created_at: DateTime<Utc>,
    pub materials: Vec<SelectedMaterial>,
    pub total_price: f64,
    pub total_weight: f64,
    pub composite_drape: f64,
    pub composite_sheen: f64,
    pub composite_breathability: f64,
    pub sound_composition: String,
    pub garment_type: GarmentType,
    pub output_code: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectedMaterial {
    pub material_id: String,
    pub material_name: String,
    pub meters: f64,
    pub layer: String,  // "outer", "lining", "accent", "trim"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GarmentType {
    Coat,
    Dress,
    Suit,
    Skirt,
    Blouse,
    Jacket,
    Trousers,
    Gown,
}

pub fn get_material_library() -> Vec<Material> {
    vec![
        Material {
            id: "silk-charmeuse-001".into(),
            name: "Silk Charmeuse".into(),
            category: MaterialCategory::Silk,
            composition: "100% Mulberry Silk".into(),
            weight_gsm: 80,
            texture: Texture::Smooth,
            color: "Midnight".into(),
            color_hex: "#1a1a3e".into(),
            origin: "Lyon, France".into(),
            price_per_meter: 89.50,
            sound_profile: SoundProfile { base_note: 72, overtone: 84, synth_type: "blade".into(), release: 2.5, cutoff: 100 },
            drape_coefficient: 0.95,
            sheen: 0.92,
            breathability: 0.75,
            pattern: None,
            image_emoji: "🌊".into(),
            description: "Liquid drape with mirror sheen. Moves like water under lights.".into(),
        },
        Material {
            id: "wool-bouclé-002".into(),
            name: "Wool Bouclé".into(),
            category: MaterialCategory::Wool,
            composition: "85% Merino Wool, 15% Nylon".into(),
            weight_gsm: 320,
            texture: Texture::Rough,
            color: "Ivory".into(),
            color_hex: "#fffff0".into(),
            origin: "Biella, Italy".into(),
            price_per_meter: 67.00,
            sound_profile: SoundProfile { base_note: 48, overtone: 55, synth_type: "saw".into(), release: 1.8, cutoff: 70 },
            drape_coefficient: 0.55,
            sheen: 0.15,
            breathability: 0.80,
            pattern: None,
            image_emoji: "🧶".into(),
            description: "Textured loop yarn. Structural yet soft. The Chanel signature.".into(),
        },
        Material {
            id: "cotton-voile-003".into(),
            name: "Cotton Voile".into(),
            category: MaterialCategory::Cotton,
            composition: "100% Egyptian Cotton".into(),
            weight_gsm: 60,
            texture: Texture::Woven,
            color: "Bone".into(),
            color_hex: "#e3dac9".into(),
            origin: "Mansoura, Egypt".into(),
            price_per_meter: 34.00,
            sound_profile: SoundProfile { base_note: 60, overtone: 72, synth_type: "sine".into(), release: 1.2, cutoff: 90 },
            drape_coefficient: 0.88,
            sheen: 0.25,
            breathability: 0.95,
            pattern: None,
            image_emoji: "☁️".into(),
            description: "Featherlight transparency. Breathes like a second skin.".into(),
        },
        Material {
            id: "leather-nappa-004".into(),
            name: "Nappa Leather".into(),
            category: MaterialCategory::Leather,
            composition: "100% Lambskin, Aniline Dye".into(),
            weight_gsm: 540,
            texture: Texture::Smooth,
            color: "Espresso".into(),
            color_hex: "#3c2415".into(),
            origin: "Pisa, Italy".into(),
            price_per_meter: 145.00,
            sound_profile: SoundProfile { base_note: 36, overtone: 48, synth_type: "hollow".into(), release: 3.0, cutoff: 60 },
            drape_coefficient: 0.40,
            sheen: 0.70,
            breathability: 0.20,
            pattern: None,
            image_emoji: "🟫".into(),
            description: "Butter-soft full grain. Ages into a personal patina.".into(),
        },
        Material {
            id: "velvet-crushed-005".into(),
            name: "Crushed Velvet".into(),
            category: MaterialCategory::Velvet,
            composition: "70% Silk, 30% Viscose".into(),
            weight_gsm: 280,
            texture: Texture::Brushed,
            color: "Emerald".into(),
            color_hex: "#1b4332".into(),
            origin: "Como, Italy".into(),
            price_per_meter: 112.00,
            sound_profile: SoundProfile { base_note: 55, overtone: 67, synth_type: "blade".into(), release: 2.0, cutoff: 85 },
            drape_coefficient: 0.78,
            sheen: 0.85,
            breathability: 0.45,
            pattern: None,
            image_emoji: "💎".into(),
            description: "Light-capturing pile. Depth that shifts with every angle.".into(),
        },
        Material {
            id: "linen Belgian-006".into(),
            name: "Belgian Linen".into(),
            category: MaterialCategory::Linen,
            composition: "100% European Flax".into(),
            weight_gsm: 200,
            texture: Texture::Woven,
            color: "Slate".into(),
            color_hex: "#708090".into(),
            origin: "Kortrijk, Belgium".into(),
            price_per_meter: 48.00,
            sound_profile: SoundProfile { base_note: 64, overtone: 76, synth_type: "beep".into(), release: 1.5, cutoff: 95 },
            drape_coefficient: 0.65,
            sheen: 0.10,
            breathability: 0.98,
            pattern: None,
            image_emoji: "🌾".into(),
            description: "Slubbed integrity. Gets better every wash. Forever fabric.".into(),
        },
        Material {
            id: "cashmere-007".into(),
            name: "Mongolian Cashmere".into(),
            category: MaterialCategory::Cashmere,
            composition: "100% Inner Mongolia Cashmere".into(),
            weight_gsm: 190,
            texture: Texture::Knitted,
            color: "Camel".into(),
            color_hex: "#c19a6b".into(),
            origin: "Ulaanbaatar, Mongolia".into(),
            price_per_meter: 195.00,
            sound_profile: SoundProfile { base_note: 52, overtone: 64, synth_type: "sine".into(), release: 3.5, cutoff: 110 },
            drape_coefficient: 0.92,
            sheen: 0.35,
            breathability: 0.88,
            pattern: None,
            image_emoji: "🐐".into(),
            description: "Undercoat fineness. Warmer than wool, lighter than air.".into(),
        },
        Material {
            id: "denim-selvedge-008".into(),
            name: "Selvedge Denim".into(),
            category: MaterialCategory::Denim,
            composition: "100% Japanese Cotton, Shuttle Loom".into(),
            weight_gsm: 420,
            texture: Texture::Ribbed,
            color: "Indigo Rope".into(),
            color_hex: "#3f51b5".into(),
            origin: "Kojima, Japan".into(),
            price_per_meter: 78.00,
            sound_profile: SoundProfile { base_note: 42, overtone: 54, synth_type: "saw".into(), release: 2.2, cutoff: 75 },
            drape_coefficient: 0.35,
            sheen: 0.05,
            breathability: 0.70,
            pattern: None,
            image_emoji: "🔷".into(),
            description: "Heritage shuttle loom. Fades unique to the wearer.".into(),
        },
    ]
}

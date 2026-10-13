use rosc::{encoder, OscMessage, OscPacket, OscType};
use std::net::UdpSocket;

const SONIC_PI_HOST: &str = "127.0.0.1";
const SONIC_PI_PORT: u16 = 4560;

pub fn send_sonic_code(code: &str) -> Result<(), String> {
    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    let msg = OscMessage {
        addr: "/run-code".into(),
        args: vec![
            OscType::String("atelier-engine".into()),
            OscType::String(code.into()),
        ],
    };
    let packet = OscPacket::Message(msg);
    let buf = encoder::encode(&packet).map_err(|e| e.to_string())?;
    socket
        .send_to(&buf, format!("{}:{}", SONIC_PI_HOST, SONIC_PI_PORT))
        .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn play_material_sound(note: u8, overtone: u8, synth: &str, release: f64, cutoff: u8) {
    let code = format!(
        "use_synth :{}\nplay {}, release: {}, cutoff: {}\nuse_synth :{}\nplay {}, release: {}, cutoff: {}, amp: 0.25",
        synth, note, release, cutoff,
        synth, overtone, release * 1.5, cutoff
    );
    let _ = send_sonic_code(&code);
}

pub fn play_customizer_build() {
    let code = r#"
use_synth :blade
notes = [60, 64, 67, 72, 76, 79]
notes.each do |n|
  play n, release: 0.4, cutoff: 110, amp: 0.4
  sleep 0.15
end
use_synth :sine
play 84, release: 2.0, cutoff: 130, amp: 0.3
"#;
    let _ = send_sonic_code(code);
}

pub fn play_page_turn() {
    let code = r#"
use_synth :noise
sleep 0.05
sample :ambi_swoosh, rate: 1.5, cutoff: 120, amp: 0.4
"#;
    let _ = send_sonic_code(code);
}

pub fn play_output_ready() {
    let code = r#"
use_synth :hollow
play_chord [48, 55, 60, 64], release: 4.0, cutoff: 100, amp: 0.5
sleep 0.5
use_synth :blade
play 72, release: 2.0, cutoff: 130, amp: 0.3
play 76, release: 2.0, cutoff: 130, amp: 0.3
"#;
    let _ = send_sonic_code(code);
}

pub fn play_selection_chime() {
    let code = r#"
use_synth :sine
play 88, release: 0.8, cutoff: 130, amp: 0.35
sleep 0.1
play 96, release: 1.2, cutoff: 130, amp: 0.25
"#;
    let _ = send_sonic_code(code);
}

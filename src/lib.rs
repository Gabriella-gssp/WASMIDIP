use wasm_bindgen::prelude::*;
use wasm_bindgen::JsValue;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize)]
pub struct NoteEventOut {
    pub note: u8,
    pub velocity: u8,
    pub start_ms: u32,
    pub duration_ms: u32,
    pub channel: u8,
}

#[derive(Serialize)]
pub struct MidiOut {
    pub format: u16,
    pub tracks: usize,
    pub timing: String,
    pub notes: Vec<NoteEventOut>,
}

#[wasm_bindgen]
pub fn hello() {
    web_sys::console::log_1(&"WASMIDIP: WASM carregou e hello() funcionou.".into());
}

#[wasm_bindgen]
pub fn parse_midi(data: &[u8]) -> Result<JsValue, JsValue> {
    let smf = midly::Smf::parse(data)
        .map_err(|e| JsValue::from_str(&format!("Erro ao parsear MIDI: {e:?}")))?;

    let format: u16 = match smf.header.format {
        midly::Format::SingleTrack => 0,
        midly::Format::Parallel => 1,
        midly::Format::Sequential => 2,
    };

    let ticks_per_beat: u16 = match smf.header.timing {
        midly::Timing::Metrical(tpb) => tpb.as_int(),
        midly::Timing::Timecode(_, _) => {
            return Err(JsValue::from_str("Timing Timecode ainda não suportado nesta versão."));
        }
    };

    let timing = format!("Metrical (ticks_per_beat={})", ticks_per_beat);

    // Tempo padrão (caso o MIDI não declare): 120 BPM
let mut us_per_beat: u32 = 500_000;

// Tenta achar um SetTempo (normalmente está em uma track "conductor")
'outer: for trk in &smf.tracks {
    for ev in trk {
        if let midly::TrackEventKind::Meta(midly::MetaMessage::Tempo(t)) = ev.kind {
            // t é u24 em microsegundos por beat
            us_per_beat = t.as_int();
            break 'outer;
        }
    }
}

let us_per_tick: f64 = us_per_beat as f64 / ticks_per_beat as f64;

    // Guardar NoteOn pendentes para calcular duração quando chegar NoteOff
    // Chave: (canal, nota) -> (start_tick, velocity)
    let mut active: HashMap<(u8, u8), (u64, u8)> = HashMap::new();
    let mut notes: Vec<NoteEventOut> = Vec::new();

    // Estratégia: percorrer cada track acumulando ticks (delta)
    for trk in &smf.tracks {
        let mut tick: u64 = 0;

        for ev in trk {
            tick += ev.delta.as_int() as u64;

            if let midly::TrackEventKind::Midi { channel, message } = ev.kind {
                let ch: u8 = channel.as_int();
                if ch == 9 {
                    continue;
                }
                match message {
                    midly::MidiMessage::NoteOn { key, vel } => {
                        let note = key.as_int();
                        let v = vel.as_int();

                        // NoteOn com velocity 0 equivale a NoteOff
                        if v == 0 {
                            if let Some((start_tick, start_vel)) = active.remove(&(ch, note)) {
                                let start_us = (start_tick as f64 * us_per_tick) as u64;
                                let end_us = (tick as f64 * us_per_tick) as u64;

                                let start_ms = (start_us / 1000) as u32;
                                let duration_ms = ((end_us.saturating_sub(start_us)) / 1000) as u32;

                                notes.push(NoteEventOut {
                                    note,
                                    velocity: start_vel,
                                    start_ms,
                                    duration_ms,
                                    channel: ch,
                                });
                            }
                        } else {
                            active.insert((ch, note), (tick, v));
                        }
                    }
                    midly::MidiMessage::NoteOff { key, .. } => {
                        let note = key.as_int();
                        if let Some((start_tick, start_vel)) = active.remove(&(ch, note)) {
                            let start_us = (start_tick as f64 * us_per_tick) as u64;
                            let end_us = (tick as f64 * us_per_tick) as u64;

                            let start_ms = (start_us / 1000) as u32;
                            let duration_ms = ((end_us.saturating_sub(start_us)) / 1000) as u32;

                            notes.push(NoteEventOut {
                                note,
                                velocity: start_vel,
                                start_ms,
                                duration_ms,
                                channel: ch,
                            });
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    // Ordenar por início para facilitar tocar no JS
    notes.sort_by_key(|n| n.start_ms);
    if notes.len() > 1500 {
    notes.truncate(1500);
    }

    let out = MidiOut {
        format,
        tracks: smf.tracks.len(),
        timing,
        notes,
    };

    serde_wasm_bindgen::to_value(&out)
        .map_err(|e| JsValue::from_str(&format!("Erro ao serializar resultado: {e}")))
}

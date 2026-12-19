//! GPIWD Core — Dragon Score & verdict engine.
//! Setiap layer memberi skor ancaman 0-100; skor gabungan menentukan verdict.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Verdict {
    Allow,
    Monitor,
    Challenge,
    Block,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerScore {
    pub layer: &'static str,
    pub score: u8, // 0 = bersih, 100 = serangan pasti
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DragonScore {
    pub total: u8,
    pub verdict: Verdict,
    pub layers: Vec<LayerScore>,
}

impl DragonScore {
    pub fn evaluate(layers: Vec<LayerScore>) -> Self {
        // Skor tertinggi mendominasi, layer lain menambah tekanan.
        let max = layers.iter().map(|l| l.score).max().unwrap_or(0) as u16;
        let extra: u16 = layers.iter().map(|l| l.score as u16).sum::<u16>() / 8;
        let total = (max + extra).min(100) as u8;
        let verdict = match total {
            0..=29 => Verdict::Allow,
            30..=59 => Verdict::Monitor,
            60..=84 => Verdict::Challenge,
            _ => Verdict::Block,
        };
        Self { total, verdict, layers }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_request_allowed() {
        let s = DragonScore::evaluate(vec![LayerScore {
            layer: "waf",
            score: 0,
            reason: "clean".into(),
        }]);
        assert_eq!(s.verdict, Verdict::Allow);
    }

    #[test]
    fn sqli_blocked() {
        let s = DragonScore::evaluate(vec![
            LayerScore { layer: "waf", score: 95, reason: "SQLi pattern".into() },
            LayerScore { layer: "identity", score: 40, reason: "new IP".into() },
        ]);
        assert_eq!(s.verdict, Verdict::Block);
    }
}

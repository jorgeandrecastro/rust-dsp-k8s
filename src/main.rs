use prometheus::{Encoder, TextEncoder, Counter, Gauge, register_counter, register_gauge};
use lazy_static::lazy_static;
use warp::Filter;
use std::time::Duration;

lazy_static! {
    static ref SAMPLES_PROCESSED: Counter = register_counter!(
        "dsp_samples_total", 
        "Nombre total d'echantillons traites"
    ).unwrap();
    
    static ref SIGNAL_VALUE: Gauge = register_gauge!(
        "dsp_current_signal_value", 
        "Valeur actuelle du signal lisse (LPF)"
    ).unwrap();
}

// --- LOGIQUE DSP ---
struct LowPassFilter {
    alpha: f32,
    last_output: f32,
}

impl LowPassFilter {
    fn new(alpha: f32) -> Self {
        Self { alpha, last_output: 0.0 }
    }

    fn filter(&mut self, input: f32) -> f32 {
        let output = self.alpha * input + (1.0 - self.alpha) * self.last_output;
        self.last_output = output;
        output
    }
}

#[tokio::main]
async fn main() {
    // 1. Setup Serveur de Métriques Prometheus
    let metrics_route = warp::path("metrics").map(|| {
        let mut buffer = Vec::new();
        let encoder = TextEncoder::new();
        let metric_families = prometheus::gather();
        encoder.encode(&metric_families, &mut buffer).unwrap();
        String::from_utf8(buffer).unwrap()
    });

    println!("Serveur de métriques lancé sur le port 9898...");
    tokio::spawn(warp::serve(metrics_route).run(([0, 0, 0, 0], 9898)));

    // 2. Boucle DSP
    let mut filter = LowPassFilter::new(0.1);
    let mut t = 0.0;

    println!("Démarrage du traitement DSP...");
    loop {
        // Génération d'un signal bruité
        let noise = (rand::random::<f32>() - 0.5) * 0.5;
        let raw_signal = f32::sin(t) + noise;

        // Application du filtre
        let clean_signal = filter.filter(raw_signal);

        // Mise à jour Prometheus
        SAMPLES_PROCESSED.inc();
        SIGNAL_VALUE.set(clean_signal as f64);

        t += 0.1;
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

// --- TESTS POUR LE CI/CD ---
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_logic() {
        let mut filter = LowPassFilter::new(0.5);
        let first = filter.filter(1.0);
        // alpha * input + (1-alpha) * last_output => 0.5 * 1.0 + 0.5 * 0.0 = 0.5
        assert_eq!(first, 0.5);
        
        let second = filter.filter(1.0);
        // 0.5 * 1.0 + 0.5 * 0.5 = 0.75
        assert_eq!(second, 0.75);
    }

    #[test]
    fn test_initial_state() {
        let filter = LowPassFilter::new(0.1);
        assert_eq!(filter.last_output, 0.0);
    }
}
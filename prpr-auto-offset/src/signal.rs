

pub trait Signal<T = f32>: Send + Sync {



    fn samples(&self, ts: &[f64]) -> Vec<T>;
}

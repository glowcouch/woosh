use crate::woosh_error;

pub fn handle_errors<E: std::fmt::Debug>(r: Result<Result<(), E>, Box<dyn std::any::Any + Send>>) {
    match r {
        Ok(inner) => {
            if let Err(e) = &inner {
                woosh_error("error", format!("{e:?}"));
            }
        }
        Err(_) => {
            // do nothing, since panics are captured in stderr
        }
    }
}

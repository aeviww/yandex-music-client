use super::Lan;
pub fn write(app: &Lan, scope: &str, text: &str) {
    app.events.log(scope, text);
}

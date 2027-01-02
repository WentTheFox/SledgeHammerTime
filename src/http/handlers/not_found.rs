/// What every path that no route answers gets
pub async fn show() -> laravel::Error {
    laravel::abort(404)
}

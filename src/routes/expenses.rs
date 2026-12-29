use crate::{
    AppState, assets, middleware, routes::expenses::types::ExpenseForm, validation::ValidatedForm,
};
use axum::{
    Router,
    extract::{Path as PathParam, State},
    response::{Html, Json, Redirect},
    routing::{get, post},
};
use minijinja::context;
use std::{path::Path, sync::Arc};
use tower_sessions::Session;

pub mod types;

pub fn router(state: Arc<AppState>) -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(list))
        .route("/new", get(new_form))
        .route("/new", post(post_form))
        .route("/{id}", get(get_expense))
        .route_layer(axum::middleware::from_fn_with_state(
            state,
            middleware::auth,
        ))
}

async fn list(State(state): State<Arc<AppState>>) -> axum::response::Result<Html<String>> {
    let templ = state.env.get_template("expenses.j2").unwrap();

    let res = match templ.render(context! { active => 1 }) {
        Ok(templ) => templ,
        Err(e) => {
            let string = format!("{e}");
            tracing::error!(string);
            return Ok(Html(string));
        }
    };

    Ok(Html(res))
}

async fn get_expense(PathParam(_id): PathParam<String>) -> axum::response::Result<Redirect> {
    Ok(Redirect::to("/"))
}

async fn new_form(State(state): State<Arc<AppState>>) -> axum::response::Result<Html<String>> {
    let templ = state.env.get_template("new-expense.j2").unwrap();

    let res = match templ.render(context! { active => 0 }) {
        Ok(templ) => templ,
        Err(e) => {
            let string = format!("{e}");
            tracing::error!(string);
            return Ok(Html(string));
        }
    };

    Ok(Html(res))
}

async fn post_form(
    session: Session,
    form: ValidatedForm<ExpenseForm>,
) -> axum::response::Result<Json<ExpenseForm>> {
    Ok(Json(form.0))
}

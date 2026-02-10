use diesel::{
    SqliteConnection,
    r2d2::{ConnectionManager, Pool, PoolError},
};

#[derive(Clone)]
pub struct AppState {
    pub pool: Pool<ConnectionManager<SqliteConnection>>,
}

impl AppState {
    pub fn new(database_url: &str) -> Result<Self, PoolError> {
        let manager = ConnectionManager::<SqliteConnection>::new(database_url);
        let pool = Pool::builder().build(manager)?;
        Ok(Self { pool })
    }
}

use repository::Repository;

#[derive(Debug, Clone)]
pub struct Service<R>
where
    R: Repository,
    Self: Send + Sync,
{
    repository: R,
}

impl<R> Service<R>
where
    R: Repository,
    Self: Send + Sync,
{
    pub const fn new(repository: R) -> Self {
        Self { repository }
    }

    pub(crate) const fn repository(&self) -> &R {
        &self.repository
    }
}

use crate::donation_record::DonationRecord;
use crate::person_field::PersonField;
use repository::Repository;
use sqlx::{Pool, Sqlite, query, query_as, types::Json};
use std::{convert::Into, error::Error};

#[derive(Debug, Clone)]
pub struct SqliteRepository
where
    Self: Send + Sync,
{
    executor: Pool<Sqlite>,
}

impl SqliteRepository
where
    Self: Send + Sync,
{
    #[must_use]
    pub const fn new(executor: Pool<Sqlite>) -> Self {
        Self { executor }
    }
}

impl Repository for SqliteRepository {
    async fn add_donation(&self, donation: rules::Donation) -> Result<(), Box<dyn Error>> {
        let donation: DonationRecord = donation.into();

        query!(
            r#"
                insert into donations (id, from_person, amount) 
                values (?, ?, ?)
            "#,
            donation.id,
            donation.from_person,
            donation.amount
        )
        .execute(&self.executor)
        .await?;

        Ok(())
    }

    async fn get_donation(&self, id: &str) -> Result<Option<rules::Donation>, Box<dyn Error>> {
        let donation = query_as!(
            DonationRecord,
            r#"
                select id, amount, from_person as "from_person: Json<PersonField>" 
                from donations 
                where id = ?
            "#,
            id
        )
        .fetch_optional(&self.executor)
        .await?;

        Ok(donation.as_ref().map(Into::into))
    }

    async fn get_donations(&self) -> Result<Vec<rules::Donation>, Box<dyn Error>> {
        let records = query_as!(
            DonationRecord,
            r#"
                select  id, amount, from_person as "from_person: Json<PersonField>"
                from donations
            "#
        )
        .fetch_all(&self.executor)
        .await?;

        let donations = records.iter().map(From::from).collect();

        Ok(donations)
    }
}

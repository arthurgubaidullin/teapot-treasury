use crate::expense_record::ExpenseRecord;
use crate::person_field::PersonField;
use crate::{account_record::AccountRecord, donation_record::DonationRecord};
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
    async fn add_donation(
        &self,
        donation: rules::Donation,
    ) -> Result<Option<rules::Donation>, Box<dyn Error>> {
        let record: DonationRecord = donation.clone().into();

        let result = query!(
            r#"
                insert into donations (id, from_person, amount) 
                values (?, ?, ?)
                on conflict (id) do nothing
            "#,
            record.id,
            record.from_person,
            record.amount
        )
        .execute(&self.executor)
        .await?;

        if result.rows_affected() == 0 {
            return Ok(None);
        }

        Ok(Some(donation))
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
        .await?
        .as_ref()
        .map(rules::recreate_donation)
        .transpose()?;

        Ok(donation)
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

        let donations = records
            .iter()
            .map(rules::recreate_donation)
            .collect::<Result<Vec<rules::Donation>, _>>()?;

        Ok(donations)
    }

    async fn add_expense(
        &self,
        expense: rules::Expense,
    ) -> Result<Option<rules::Expense>, Box<dyn Error>> {
        let record: ExpenseRecord = expense.clone().into();

        let result = query!(
            r#"
                insert into expenses (id, amount) 
                values (?, ?)
                on conflict (id) do nothing
            "#,
            record.id,
            record.amount
        )
        .execute(&self.executor)
        .await?;

        if result.rows_affected() == 0 {
            return Ok(None);
        }

        Ok(Some(expense))
    }

    async fn get_expenses(&self) -> Result<Vec<rules::Expense>, Box<dyn Error>> {
        let records = query_as!(
            ExpenseRecord,
            r#"
                select  id, amount
                from expenses
            "#
        )
        .fetch_all(&self.executor)
        .await?;

        let expenses = records
            .iter()
            .map(rules::recreate_expense)
            .collect::<Result<Vec<rules::Expense>, _>>()?;

        Ok(expenses)
    }

    async fn create_account(&self, account: rules::Account) -> Result<(), Box<dyn Error>> {
        let account: AccountRecord = account.into();

        query!(
            r#"
                insert into accounts (id, balance) 
                values (?, ?)
            "#,
            account.id,
            account.balance
        )
        .execute(&self.executor)
        .await?;

        Ok(())
    }

    async fn update_accounts(&self, accounts: Vec<rules::Account>) -> Result<(), Box<dyn Error>> {
        let accounts: Vec<AccountRecord> = accounts.into_iter().map(From::from).collect();

        let mut tx = self.executor.begin().await?;

        for account in accounts {
            query!(
                r#" 
                    update accounts
                    set balance = ?
                    where id = ?
                "#,
                account.balance,
                account.id
            )
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;

        Ok(())
    }

    async fn get_account(&self, id: &str) -> Result<Option<rules::Account>, Box<dyn Error>> {
        let record = query_as!(
            AccountRecord,
            r#"
                select  id, balance
                from accounts
                where id = ?
            "#,
            id
        )
        .fetch_optional(&self.executor)
        .await?;

        let account = record.as_ref().map(From::from);

        Ok(account)
    }

    async fn get_accounts(&self) -> Result<Vec<rules::Account>, Box<dyn Error>> {
        let records = query_as!(
            AccountRecord,
            r#"
                select  id, balance
                from accounts
            "#
        )
        .fetch_all(&self.executor)
        .await?;

        let accounts = records.iter().map(From::from).collect();

        Ok(accounts)
    }
}

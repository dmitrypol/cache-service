use sea_orm_migration::prelude::*;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![Box::new(CreateClusters)]
    }
}

#[derive(DeriveMigrationName)]
struct CreateClusters;

#[async_trait::async_trait]
impl MigrationTrait for CreateClusters {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .create_table(
                Table::create()
                    .table(Clusters::Table)
                    .if_not_exists()
                    .col(
                        ColumnDef::new(Clusters::ClusterId)
                            .string()
                            .primary_key()
                            .not_null(),
                    )
                    .col(ColumnDef::new(Clusters::DisplayName).string().not_null())
                    .col(
                        ColumnDef::new(Clusters::SoftwareVersion)
                            .string()
                            .not_null(),
                    )
                    .col(ColumnDef::new(Clusters::ClusterMode).string().not_null())
                    .col(
                        ColumnDef::new(Clusters::NodeMemoryInGbs)
                            .integer()
                            .not_null(),
                    )
                    .col(ColumnDef::new(Clusters::NodeCount).integer().not_null())
                    .col(ColumnDef::new(Clusters::ShardCount).integer().not_null())
                    .col(ColumnDef::new(Clusters::LifecycleState).string().not_null())
                    .col(ColumnDef::new(Clusters::LifecycleDetails).string())
                    .col(
                        ColumnDef::new(Clusters::TimeCreated)
                            .big_integer()
                            .not_null(),
                    )
                    .col(
                        ColumnDef::new(Clusters::TimeUpdated)
                            .big_integer()
                            .not_null(),
                    )
                    .to_owned(),
            )
            .await?;
        manager
            .create_index(
                Index::create()
                    .name("clusters_retention")
                    .table(Clusters::Table)
                    .col(Clusters::LifecycleState)
                    .col(Clusters::TimeUpdated)
                    .to_owned(),
            )
            .await
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .drop_table(Table::drop().table(Clusters::Table).to_owned())
            .await
    }
}

#[derive(DeriveIden)]
enum Clusters {
    Table,
    ClusterId,
    DisplayName,
    SoftwareVersion,
    ClusterMode,
    NodeMemoryInGbs,
    NodeCount,
    ShardCount,
    LifecycleState,
    LifecycleDetails,
    TimeCreated,
    TimeUpdated,
}

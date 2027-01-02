//! Stores what the tutor needs in PostgreSQL.

use katalab_core::kernel::{Actor, Error, Kind, Result, Time, Uuid, async_trait, refusal};
use katalab_core::tutor::{
    self, AccountSum, Allow, Books, Function, Message, Model, Place, Price, Provider, Report,
    SavedPicture, Set, Settings, Since, Spent, Sum, Usage,
};
use sqlx::postgres::{PgConnection, PgPool, PgRow};
use sqlx::{Row, query, query_as, query_scalar};

pub struct Store(pub PgPool);

/// What an insert or update says if there is nothing to change.
fn none(what: &str) -> Error {
    refusal(Kind::NotFound, format!("there is no such {what}"))
}

/// Turns the word of the database that something is still in use into a refusal.
fn in_use(e: sqlx::Error, msg: &str) -> Error {
    match &e {
        sqlx::Error::Database(d) if d.is_foreign_key_violation() => {
            refusal(Kind::Precondition, msg)
        }
        _ => e.into(),
    }
}

fn settings(r: &PgRow) -> Result<Settings> {
    Ok(Settings {
        enabled: r.try_get("enabled")?,
        per_minute: r.try_get("per_minute")?,
        per_day: r.try_get("per_day")?,
        per_address_day: r.try_get("per_address_day")?,
        day_budget: r.try_get("day_budget")?,
        month_budget: r.try_get("month_budget")?,
        review_weight: r.try_get("review_weight")?,
        warned: r.try_get("warned")?,
    })
}

fn provider(r: &PgRow) -> Result<Provider> {
    Ok(Provider {
        id: r.try_get("id")?,
        name: r.try_get("name")?,
        kind: tutor::Kind::parse(r.try_get("kind")?),
        url: r.try_get("url")?,
        sealed_key: r.try_get("sealed_key")?,
        enabled: r.try_get("enabled")?,
    })
}

fn model(r: &PgRow) -> Result<Model> {
    Ok(Model {
        id: r.try_get("id")?,
        provider_id: r.try_get("provider_id")?,
        name: r.try_get("name")?,
        price: Price {
            input: r.try_get("input_price")?,
            cached: r.try_get("cached_price")?,
            output: r.try_get("output_price")?,
        },
        effort: r.try_get("effort")?,
        enabled: r.try_get("enabled")?,
    })
}

fn function(r: &PgRow) -> Result<Function> {
    Ok(Function {
        id: r.try_get("id")?,
        name: r.try_get("name")?,
        place: Place::parse(r.try_get("place")?),
        instructions: r.try_get("instructions")?,
        former: r.try_get("former")?,
        model: r.try_get("model_id")?,
        second: r.try_get("second_model_id")?,
        max_output: r.try_get("max_output")?,
        admins_only: r.try_get("admins_only")?,
        enabled: r.try_get("enabled")?,
        may_change: r.try_get("may_change")?,
        may_draw: r.try_get("may_draw")?,
    })
}

macro_rules! messages {
    ($rest:literal) => {
        concat!(
            "SELECT id, exercise_id, text, answer, incomplete, reported, created_at, \
             parts::text AS parts FROM tutor_messages ",
            $rest
        )
    };
}

fn message(r: &PgRow) -> Result<Message> {
    Ok(Message {
        id: r.try_get("id")?,
        exercise_id: r.try_get("exercise_id")?,
        text: r.try_get("text")?,
        answer: r.try_get("answer")?,
        incomplete: r.try_get("incomplete")?,
        reported: r.try_get("reported")?,
        created_at: r.try_get("created_at")?,
        parts: serde_json::from_str(r.try_get("parts")?)?,
    })
}

fn picture(r: &PgRow) -> Result<SavedPicture> {
    Ok(SavedPicture {
        id: r.try_get("id")?,
        exercise_id: r.try_get("exercise_id")?,
        language: r.try_get("language")?,
        about: r.try_get("about")?,
        picture: serde_json::from_str(r.try_get("picture")?)?,
        published: r.try_get("published")?,
        shown: r.try_get("shown")?,
        created_at: r.try_get("created_at")?,
    })
}

/// What was spent since `day` and since `month`.
async fn cost(db: &mut PgConnection, day: Time, month: Time) -> Result<(i64, i64)> {
    let sums = query_as(
        "SELECT COALESCE(sum(cost) FILTER (WHERE created_at >= $1), 0)::bigint, \
         COALESCE(sum(cost), 0)::bigint FROM tutor_usage WHERE created_at >= $2",
    );
    Ok(sums.bind(day).bind(month).fetch_one(db).await?)
}

async fn spent(db: &mut PgConnection, actor: &Actor, from: Since) -> Result<Spent> {
    // A review weighs more than a question (FR-009 of spec 010).
    let asked = query_as(
        "SELECT COALESCE(sum(weight) FILTER (WHERE created_at > $2), 0)::bigint, \
         COALESCE(sum(weight), 0)::bigint \
         FROM tutor_usage WHERE account_id = $1 AND NOT again AND created_at >= $3",
    );
    let asked = asked.bind(actor.id).bind(from.minute).bind(from.day);
    let (minute, day) = asked.fetch_one(&mut *db).await?;
    let (today, month) = cost(db, from.day, from.month).await?;
    let blocked = query_scalar("SELECT EXISTS (SELECT FROM tutor_blocked WHERE account_id = $1)");
    Ok(Spent {
        minute,
        day,
        today,
        month,
        blocked: blocked.bind(actor.id).fetch_one(db).await?,
    })
}

async fn sums(db: &mut PgConnection, sql: &'static str, from: Time) -> Result<Vec<Sum>> {
    let rows = query_as(sql).bind(from).fetch_all(db).await?.into_iter();
    let sum = |(name, cost, answers)| Sum {
        name,
        cost,
        answers,
    };
    Ok(rows.map(sum).collect())
}

#[async_trait]
impl tutor::Store for Store {
    async fn set(&self) -> Result<Set> {
        // One look at all of it.
        let begin = "BEGIN ISOLATION LEVEL REPEATABLE READ READ ONLY";
        let mut tx = self.0.begin_with(begin).await?;
        let row = query("SELECT * FROM tutor_settings");
        let settings = settings(&row.fetch_one(&mut *tx).await?)?;
        let rows = query("SELECT * FROM tutor_providers ORDER BY id");
        let providers = rows.fetch_all(&mut *tx).await?;
        let rows = query("SELECT * FROM tutor_models ORDER BY id");
        let models = rows.fetch_all(&mut *tx).await?;
        let rows = query("SELECT * FROM tutor_functions ORDER BY id");
        let functions = rows.fetch_all(&mut *tx).await?;
        tx.commit().await?;
        Ok(Set {
            settings,
            providers: providers.iter().map(provider).collect::<Result<_>>()?,
            models: models.iter().map(model).collect::<Result<_>>()?,
            functions: functions.iter().map(function).collect::<Result<_>>()?,
        })
    }

    async fn agreed(&self, actor: &Actor) -> Result<Vec<Uuid>> {
        let list = query_scalar("SELECT provider_id FROM tutor_agreements WHERE account_id = $1");
        Ok(list.bind(actor.id).fetch_all(&self.0).await?)
    }

    async fn agree(&self, actor: &Actor, providers: &[Uuid], now: Time) -> Result<()> {
        query(
            "INSERT INTO tutor_agreements (account_id, provider_id, agreed_at) \
             SELECT $1, id, $2 FROM tutor_providers WHERE id = ANY($3) ON CONFLICT DO NOTHING",
        )
        .bind(actor.id)
        .bind(now)
        .bind(providers)
        .execute(&self.0)
        .await?;
        Ok(())
    }

    async fn messages(&self, actor: &Actor, exercise: &str) -> Result<Vec<Message>> {
        let list = messages!("WHERE account_id = $1 AND exercise_id = $2 ORDER BY id");
        let list = query(list).bind(actor.id).bind(exercise);
        list.fetch_all(&self.0).await?.iter().map(message).collect()
    }

    async fn add_message(&self, actor: &Actor, m: &Message) -> Result<()> {
        query(
            "INSERT INTO tutor_messages (id, account_id, exercise_id, text, answer, incomplete, \
             created_at, parts) VALUES ($1, $2, $3, $4, $5, $6, $7, $8::text::jsonb)",
        )
        .bind(m.id)
        .bind(actor.id)
        .bind(&m.exercise_id)
        .bind(&m.text)
        .bind(m.answer)
        .bind(m.incomplete)
        .bind(m.created_at)
        .bind(serde_json::to_string(&m.parts)?)
        .execute(&self.0)
        .await?;
        Ok(())
    }

    async fn message(&self, actor: &Actor, id: Uuid) -> Result<Message> {
        let row = query(messages!("WHERE id = $1 AND account_id = $2 AND answer"));
        let row = row.bind(id).bind(actor.id).fetch_optional(&self.0).await?;
        message(&row.ok_or_else(|| none("answer"))?)
    }

    async fn clear(&self, actor: &Actor, exercise: &str) -> Result<()> {
        query("DELETE FROM tutor_messages WHERE account_id = $1 AND (exercise_id = $2 OR $2 = '')")
            .bind(actor.id)
            .bind(exercise)
            .execute(&self.0)
            .await?;
        Ok(())
    }

    async fn report(&self, actor: &Actor, id: Uuid) -> Result<()> {
        let done = query(
            "UPDATE tutor_messages SET reported = true \
             WHERE id = $1 AND account_id = $2 AND answer",
        );
        let done = done.bind(id).bind(actor.id).execute(&self.0).await?;
        match done.rows_affected() {
            0 => Err(none("answer")),
            _ => Ok(()),
        }
    }

    async fn pictures(&self, published_only: bool) -> Result<Vec<SavedPicture>> {
        let list = query(
            "SELECT id, exercise_id, language, about, picture::text AS picture, published, \
             shown, created_at FROM tutor_pictures WHERE published OR NOT $1 \
             ORDER BY published, id DESC LIMIT 500",
        );
        let list = list.bind(published_only).fetch_all(&self.0).await?;
        list.iter().map(picture).collect()
    }

    async fn add_picture(&self, p: &SavedPicture, message: Uuid, position: i32) -> Result<()> {
        query(
            "INSERT INTO tutor_pictures (id, message_id, position, exercise_id, language, about, \
             picture, published, created_at) \
             VALUES ($1, $2, $3, $4, $5, $6, $7::text::jsonb, $8, $9) \
             ON CONFLICT (message_id, position) DO NOTHING",
        )
        .bind(p.id)
        .bind(message)
        .bind(position)
        .bind(&p.exercise_id)
        .bind(&p.language)
        .bind(&p.about)
        .bind(serde_json::to_string(&p.picture)?)
        .bind(p.published)
        .bind(p.created_at)
        .execute(&self.0)
        .await?;
        Ok(())
    }

    async fn save_picture(&self, p: &SavedPicture) -> Result<()> {
        let done = query(
            "UPDATE tutor_pictures SET language = $2, about = $3, picture = $4::text::jsonb, \
             published = $5 WHERE id = $1",
        )
        .bind(p.id)
        .bind(&p.language)
        .bind(&p.about)
        .bind(serde_json::to_string(&p.picture)?)
        .bind(p.published)
        .execute(&self.0)
        .await?;
        match done.rows_affected() {
            0 => Err(none("picture")),
            _ => Ok(()),
        }
    }

    async fn delete_picture(&self, id: Uuid) -> Result<()> {
        let gone = query("DELETE FROM tutor_pictures WHERE id = $1");
        gone.bind(id).execute(&self.0).await?;
        Ok(())
    }

    async fn shown(&self, id: Uuid) -> Result<()> {
        let count = query("UPDATE tutor_pictures SET shown = shown + 1 WHERE id = $1");
        count.bind(id).execute(&self.0).await?;
        Ok(())
    }

    // The lock on the settings makes one wait for the other.
    async fn reserve(&self, actor: &Actor, u: &Usage, from: Since, allow: Allow<'_>) -> Result<()> {
        let mut tx = self.0.begin().await?;
        let row = query("SELECT * FROM tutor_settings FOR UPDATE");
        let settings = settings(&row.fetch_one(&mut *tx).await?)?;
        let spent = spent(&mut tx, actor, from).await?;
        allow(&settings, &spent)?;
        query(
            "INSERT INTO tutor_usage (id, account_id, function, model, cost, again, created_at, \
             weight) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(u.id)
        .bind(actor.id)
        .bind(&u.function)
        .bind(&u.model)
        .bind(u.cost)
        .bind(u.again)
        .bind(u.at)
        .bind(u.weight())
        .execute(&mut *tx)
        .await?;
        Ok(tx.commit().await?)
    }

    async fn spent(&self, actor: &Actor, from: Since) -> Result<Spent> {
        let mut tx = self.0.begin().await?;
        let spent = spent(&mut tx, actor, from).await?;
        tx.commit().await?;
        Ok(spent)
    }

    async fn settle(&self, id: Uuid, paid: i64, month: Time) -> Result<i64> {
        let mut tx = self.0.begin().await?;
        let set = query("UPDATE tutor_usage SET cost = $2 WHERE id = $1");
        set.bind(id).bind(paid).execute(&mut *tx).await?;
        let (_, sum) = cost(&mut tx, month, month).await?;
        tx.commit().await?;
        Ok(sum)
    }

    async fn warned(&self, month: &str) -> Result<bool> {
        let first = query("UPDATE tutor_settings SET warned = $1 WHERE warned <> $1");
        let first = first.bind(month).execute(&self.0).await?;
        Ok(first.rows_affected() == 1)
    }

    async fn forget(&self, before: Time) -> Result<()> {
        let mut tx = self.0.begin().await?;
        query(
            "DELETE FROM tutor_messages m WHERE NOT EXISTS (SELECT FROM tutor_messages n \
             WHERE n.account_id = m.account_id AND n.exercise_id = m.exercise_id \
             AND n.created_at >= $1)",
        )
        .bind(before)
        .execute(&mut *tx)
        .await?;
        query(
            "UPDATE tutor_usage SET account_id = NULL \
             WHERE account_id IS NOT NULL AND created_at < $1",
        )
        .bind(before)
        .execute(&mut *tx)
        .await?;
        Ok(tx.commit().await?)
    }

    // Another budget for the month is worth another warning.
    async fn save_settings(&self, s: &Settings) -> Result<()> {
        query(
            "UPDATE tutor_settings SET \
             warned = CASE WHEN month_budget = $6 THEN warned ELSE '' END, enabled = $1, \
             per_minute = $2, per_day = $3, per_address_day = $4, day_budget = $5, \
             month_budget = $6, review_weight = $7",
        )
        .bind(s.enabled)
        .bind(s.per_minute)
        .bind(s.per_day)
        .bind(s.per_address_day)
        .bind(s.day_budget)
        .bind(s.month_budget)
        .bind(s.review_weight)
        .execute(&self.0)
        .await?;
        Ok(())
    }

    async fn save_provider(&self, p: &Provider, moved: bool) -> Result<()> {
        let mut tx = self.0.begin().await?;
        if moved {
            let end = query("DELETE FROM tutor_agreements WHERE provider_id = $1");
            end.bind(p.id).execute(&mut *tx).await?;
        }
        query(
            "INSERT INTO tutor_providers (id, name, kind, url, sealed_key, enabled) \
             VALUES ($1, $2, $3, $4, $5, $6) \
             ON CONFLICT (id) DO UPDATE SET name = excluded.name, kind = excluded.kind, \
             url = excluded.url, sealed_key = excluded.sealed_key, enabled = excluded.enabled",
        )
        .bind(p.id)
        .bind(&p.name)
        .bind(p.kind.as_str())
        .bind(&p.url)
        .bind(&p.sealed_key)
        .bind(p.enabled)
        .execute(&mut *tx)
        .await?;
        Ok(tx.commit().await?)
    }

    async fn delete_provider(&self, id: Uuid) -> Result<()> {
        let gone = query("DELETE FROM tutor_providers WHERE id = $1").bind(id);
        let gone = gone.execute(&self.0).await;
        let used = "this provider still has models; delete them first";
        gone.map(|_| ()).map_err(|e| in_use(e, used))
    }

    async fn save_model(&self, m: &Model) -> Result<()> {
        query(
            "INSERT INTO tutor_models (id, provider_id, name, input_price, cached_price, \
             output_price, effort, enabled) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
             ON CONFLICT (id) DO UPDATE SET provider_id = excluded.provider_id, \
             name = excluded.name, input_price = excluded.input_price, \
             cached_price = excluded.cached_price, output_price = excluded.output_price, \
             effort = excluded.effort, enabled = excluded.enabled",
        )
        .bind(m.id)
        .bind(m.provider_id)
        .bind(&m.name)
        .bind(m.price.input)
        .bind(m.price.cached)
        .bind(m.price.output)
        .bind(&m.effort)
        .bind(m.enabled)
        .execute(&self.0)
        .await?;
        Ok(())
    }

    async fn delete_model(&self, id: Uuid) -> Result<()> {
        let gone = query("DELETE FROM tutor_models WHERE id = $1").bind(id);
        let gone = gone.execute(&self.0).await;
        let used = "a function uses this model; choose another one there first";
        gone.map(|_| ()).map_err(|e| in_use(e, used))
    }

    async fn save_function(&self, f: &Function) -> Result<()> {
        query(
            "INSERT INTO tutor_functions (id, name, place, instructions, former, model_id, \
             second_model_id, max_output, admins_only, enabled, may_change, may_draw) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) \
             ON CONFLICT (id) DO UPDATE SET name = excluded.name, place = excluded.place, \
             instructions = excluded.instructions, former = excluded.former, \
             model_id = excluded.model_id, second_model_id = excluded.second_model_id, \
             max_output = excluded.max_output, admins_only = excluded.admins_only, \
             enabled = excluded.enabled, may_change = excluded.may_change, \
             may_draw = excluded.may_draw",
        )
        .bind(&f.id)
        .bind(&f.name)
        .bind(f.place.as_str())
        .bind(&f.instructions)
        .bind(&f.former)
        .bind(f.model)
        .bind(f.second)
        .bind(f.max_output)
        .bind(f.admins_only)
        .bind(f.enabled)
        .bind(f.may_change)
        .bind(f.may_draw)
        .execute(&self.0)
        .await?;
        Ok(())
    }

    async fn delete_function(&self, id: &str) -> Result<()> {
        let gone = query("DELETE FROM tutor_functions WHERE id = $1");
        gone.bind(id).execute(&self.0).await?;
        Ok(())
    }

    async fn block(&self, account: Uuid, blocked: bool) -> Result<()> {
        let sql = match blocked {
            true => {
                "INSERT INTO tutor_blocked (account_id) SELECT id FROM accounts WHERE id = $1 \
                 ON CONFLICT DO NOTHING"
            }
            false => "DELETE FROM tutor_blocked WHERE account_id = $1",
        };
        query(sql).bind(account).execute(&self.0).await?;
        Ok(())
    }

    async fn dismiss(&self, message: Uuid) -> Result<()> {
        let done = query("UPDATE tutor_messages SET reported = false WHERE id = $1");
        done.bind(message).execute(&self.0).await?;
        Ok(())
    }

    async fn books(&self, from: Time, at: Since) -> Result<Books> {
        let mut db = self.0.acquire().await?;
        let (today, month) = cost(&mut db, at.day, at.month).await?;
        let days = "SELECT to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD')::text, \
             sum(cost)::bigint, count(*) \
             FROM tutor_usage WHERE created_at >= $1 GROUP BY 1 ORDER BY 1";
        let days = sums(&mut db, days, from).await?;
        let functions = "SELECT function, sum(cost)::bigint, count(*) \
             FROM tutor_usage WHERE created_at >= $1 GROUP BY 1 ORDER BY 2 DESC, 1";
        let functions = sums(&mut db, functions, from).await?;
        let models = "SELECT model, sum(cost)::bigint, count(*) \
             FROM tutor_usage WHERE created_at >= $1 GROUP BY 1 ORDER BY 2 DESC, 1";
        let models = sums(&mut db, models, from).await?;
        // The twenty who cost most, and everybody who is blocked.
        let accounts = query_as(
            "SELECT a.id, a.email, COALESCE(u.cost, 0)::bigint AS cost, \
             COALESCE(u.answers, 0)::bigint AS answers, \
             (b.account_id IS NOT NULL)::boolean AS blocked \
             FROM accounts a \
             LEFT JOIN (SELECT t.account_id, sum(t.cost) AS cost, count(*) AS answers \
                 FROM tutor_usage t WHERE t.created_at >= $1 GROUP BY 1 \
                 ORDER BY 2 DESC LIMIT 20) u ON u.account_id = a.id \
             LEFT JOIN tutor_blocked b ON b.account_id = a.id \
             WHERE u.account_id IS NOT NULL OR b.account_id IS NOT NULL \
             ORDER BY cost DESC, a.email",
        );
        let accounts = accounts.bind(from).fetch_all(&mut *db).await?.into_iter();
        let account = |(id, email, cost, answers, blocked)| AccountSum {
            id,
            email,
            cost,
            answers,
            blocked,
        };
        // The question of a reported answer is the newest one before it.
        let reports = query(
            "SELECT a.id, a.exercise_id, a.text, a.answer, a.incomplete, a.reported, \
             a.created_at, a.parts::text AS parts, \
             COALESCE((SELECT q.text FROM tutor_messages q \
                 WHERE q.account_id = a.account_id AND q.exercise_id = a.exercise_id \
                 AND NOT q.answer AND q.id < a.id \
                 ORDER BY q.id DESC LIMIT 1), '')::text AS question \
             FROM tutor_messages a WHERE a.reported ORDER BY a.id DESC LIMIT 100",
        );
        let reports = reports.fetch_all(&mut *db).await?;
        let report = |r: &PgRow| -> Result<Report> {
            Ok(Report {
                message: message(r)?,
                question: r.try_get("question")?,
            })
        };
        Ok(Books {
            today,
            month,
            days,
            functions,
            models,
            accounts: accounts.map(account).collect(),
            reports: reports.iter().map(report).collect::<Result<_>>()?,
        })
    }
}

#[cfg(test)]
mod tests;

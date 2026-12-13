use crate::api::Jadwal;
use crate::error::AppError;
use crate::storage::{self};
use crate::{api, notify, utils};

pub async fn handle_next_pray(is_no_notify: bool) -> Result<(), AppError> {
    let mut schedule = storage::read_config()?;
    if storage::need_update()? {
        let res = api::get_jadwal_sholat(&schedule.province, &schedule.kabkota).await?;
        storage::write_config(&res)?;
        schedule = storage::read_config()?;
    }

    let day_now = utils::time_now();
    let jadwal = &schedule.data[day_now - 1];

    check_next_pray(jadwal, is_no_notify)?;
    Ok(())
}

fn check_next_pray(jadwal: &Jadwal, is_no_notify: bool) -> Result<(), AppError> {
    let now = format_time_string_to_minute(&utils::now())?;
    let subuh = format_time_string_to_minute(&jadwal.subuh)?;
    let dzuhur = format_time_string_to_minute(&jadwal.dzuhur)?;
    let ashar = format_time_string_to_minute(&jadwal.ashar)?;
    let magrib = format_time_string_to_minute(&jadwal.maghrib)?;
    let isya = format_time_string_to_minute(&jadwal.isya)?;

    let handle_difference = |time: u16, time2: u16, desc: &str| {
        let difference = time.abs_diff(time2);
        let jadwal = match desc.to_lowercase().as_str() {
            "subuh" => &jadwal.subuh,
            "dzuhur" => &jadwal.dzuhur,
            "ashar" => &jadwal.ashar,
            "maghrib" => &jadwal.maghrib,
            "isya" => &jadwal.isya,
            _ => "",
        };

        if difference > 10 {
            println!("{}: {}", desc, jadwal);
        } else {
            let message = format!("{} in {} minutes", desc, difference);
            if !is_no_notify {
                notify::notify_send(&message);
            }
            println!("{}", message);
        }
    };

    if now < subuh {
        handle_difference(now, subuh, "Subuh");
    } else if now < dzuhur {
        handle_difference(now, dzuhur, "Dzuhur");
    } else if now < ashar {
        handle_difference(now, ashar, "Ashar");
    } else if now < magrib {
        handle_difference(now, magrib, "Maghrib");
    } else if now < isya {
        handle_difference(now, isya, "Isya");
    } else {
        handle_difference(now, subuh, "Subuh");
    }

    Ok(())
}

fn format_time_string_to_minute(time: &str) -> Result<u16, AppError> {
    let time: Vec<&str> = time.split(':').collect();
    let hours = time[0]
        .parse::<u16>()
        .map_err(|e| AppError::Other(e.to_string()))?
        * 60;
    let minutes = time[1]
        .parse::<u16>()
        .map_err(|e| AppError::Other(e.to_string()))?;

    Ok(hours + minutes)
}

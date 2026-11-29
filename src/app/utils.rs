use ratatui::{
    Frame,
    style::{Color, Stylize},
    widgets::Paragraph,
};

use crate::{
    api::{Jadwal, Schedule},
    error::AppError,
    notify, utils,
};

pub fn background_color(frame: &mut Frame, color: Color) {
    let background = Paragraph::new("").bg(color);
    frame.render_widget(background, frame.area());
}

pub fn next_pray_notify(shalat: &Schedule) -> Result<(), AppError> {
    let day_now = utils::time_now();
    let jadwal = &shalat.data[day_now - 1];

    check_next_pray(jadwal)?;
    Ok(())
}

fn check_next_pray(jadwal: &Jadwal) -> Result<(), AppError> {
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

        if difference > 5 {
            let message = format!("Next pray: {} - {}", desc, jadwal);
            notify::notify_send(&message);
        } else {
            let message = format!("{} in {} minutes", desc, difference);
            notify::notify_send(&message);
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

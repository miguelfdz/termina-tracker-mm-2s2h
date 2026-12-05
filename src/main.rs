use std::{
    env,
    error::Error,
    ffi::OsStr,
    fs,
    io::{self, BufRead, Write},
};

use serde::Serialize;
use termina_tracker::{Category, Report, State, Summary, analyze};

use termina_tracker::hints;

fn print_summary(title: &str, summary: &Summary, details: bool) {
    println!("\n{} ({})", title, summary.slot.key());
    if let Some(issue) = summary.issue {
        println!("  Evidencia de la instantánea: {issue:?}");
    }
    println!(
        "  Piezas: {}/52 recolectadas, {} pendientes, {} indeterminadas",
        summary.pieces.collected, summary.pieces.missing, summary.pieces.unknown
    );
    println!(
        "  Contenedores: {}/4 recolectados, {} pendientes, {} indeterminados",
        summary.containers.collected, summary.containers.missing, summary.containers.unknown
    );
    let health = &summary.health;
    println!(
        "  Vida: {:?} | capacidad guardada/esperada: {:?}/{:?} (16 unidades/corazón), fracción guardada/esperada: {:?}/{:?}",
        health.status,
        health.observed_capacity_units,
        health.expected_capacity_units,
        health.observed_piece_remainder,
        health.expected_piece_remainder
    );
    if details {
        for check in &summary.checks {
            if check.state != State::Collected {
                println!(
                    "  {}  {}{}",
                    check.state.label(),
                    check.rule.name,
                    check
                        .issue
                        .map(|issue| format!(" ({issue:?})"))
                        .unwrap_or_default()
                );
            }
        }
    }
    for (label, category) in [
        ("Canciones", Category::Song),
        ("Máscaras", Category::Mask),
        ("Botellas", Category::Bottle),
        ("Equipo y mejoras permanentes", Category::Equipment),
        ("Recompensas de Grandes Hadas", Category::Fairy),
        (
            "Premios principales de las casas de Skulltulas",
            Category::SpiderHouse,
        ),
    ] {
        let counts = summary.progress.counts(category);
        let total = counts.collected + counts.missing + counts.unknown;
        println!(
            "  {label}: {}/{total} recolectadas, {} pendientes, {} indeterminadas",
            counts.collected, counts.missing, counts.unknown
        );
        if details {
            for check in
                summary.progress.checks.iter().filter(|check| {
                    check.rule.category == category && check.state != State::Collected
                })
            {
                print!("    {}  {}", check.state.label(), check.rule.name);
                if let Some(issue) = check.issue {
                    print!(" ({issue:?})");
                }
                println!();
            }
        }
    }
    if details && summary.issue.is_none() {
        let tokens = &summary.progress.spider_tokens;
        let display = |count: Option<u16>| {
            count.map_or_else(|| "indeterminado".to_owned(), |value| format!("{value}/30"))
        };
        println!(
            "  Fichas de Skulltula del ciclo actual: Pantano {}, Costa {}",
            display(tokens.swamp),
            display(tokens.oceanside)
        );
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let Some(path) = args.next() else {
        return prompt_for_save();
    };
    let mut json = false;
    let mut spoilers = false;
    for option in args {
        match option.to_str() {
            Some("--json") if !json => json = true,
            Some("--spoilers") if !spoilers => spoilers = true,
            _ => return Err("Uso: termina-tracker <partida.json> [--json] [--spoilers]".into()),
        }
    }
    let report = read_report(&path)?;
    if json {
        let mut out = io::stdout().lock();
        if spoilers {
            serde_json::to_writer_pretty(
                &mut out,
                &ReportWithSpoilers {
                    report: &report,
                    spoilers: hints::pending(&report.effective),
                },
            )?;
        } else {
            serde_json::to_writer_pretty(&mut out, &report)?;
        }
        writeln!(out)?;
    } else {
        print_report(&report);
        if spoilers {
            print_spoilers(&hints::pending(&report.effective));
        }
    }
    Ok(())
}

#[derive(Serialize)]
struct ReportWithSpoilers<'a> {
    #[serde(flatten)]
    report: &'a Report,
    spoilers: Vec<hints::Spoiler<'a>>,
}

fn prompt_for_save() -> Result<(), Box<dyn Error>> {
    let mut input = io::stdin().lock();
    let mut line = String::new();
    println!("Termina Tracker");
    let report = loop {
        println!(
            "Pega la ruta de la partida JSON y pulsa Enter. Para salir, pulsa Enter sin ruta."
        );
        io::stdout().flush()?;
        line.clear();
        input.read_line(&mut line)?;
        let path = line.trim().trim_matches('"');
        if path.is_empty() {
            return Ok(());
        }
        match read_report(OsStr::new(path)) {
            Ok(report) => break report,
            Err(error) => eprintln!("No se pudo analizar {path}: {error}"),
        }
    };
    print_report(&report);
    let spoilers = hints::pending(&report.effective);
    if !spoilers.is_empty() {
        println!(
            "\nEscribe S y pulsa Enter para ver los spoilers de los pendientes. Enter para cerrar."
        );
        io::stdout().flush()?;
        line.clear();
        input.read_line(&mut line)?;
        if !line.trim().eq_ignore_ascii_case("s") {
            return Ok(());
        }
        print_spoilers(&spoilers);
    }
    println!("\nPulsa Enter para cerrar.");
    io::stdout().flush()?;
    line.clear();
    input.read_line(&mut line)?;
    Ok(())
}

fn read_report(path: &OsStr) -> Result<Report, Box<dyn Error>> {
    Ok(analyze(&fs::read(path)?)?)
}

fn print_report(report: &Report) {
    print_summary("Nuevo ciclo", &report.new_cycle, false);
    print_summary("Búho", &report.owl, false);
    print_summary("Resultado efectivo", &report.effective, true);
}

fn print_spoilers(spoilers: &[hints::Spoiler<'_>]) {
    if spoilers.is_empty() {
        println!("\nNo hay checks pendientes con pistas en el resultado efectivo.");
        return;
    }
    println!("\nSpoilers de los checks pendientes");
    for spoiler in spoilers {
        println!("\n  {}\n  {}", spoiler.name, spoiler.instructions);
    }
}

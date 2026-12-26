use esr_core::game::{MeterMode, Session, Tool};
use esr_core::ohm::{solve_ohm, OhmTriple};
use esr_core::{
    case_unlocked, cases, gpu_catalog, lesson_unlocked, lessons, t, Lang, Progress, Text,
};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;

use crate::canvas_board::BoardCanvas;
use crate::storage::{
    launch_native_bench, load_progress, load_tauri_save, save_progress, spawn_interval,
};
use crate::widgets::{Ammeter, Knob, SevenSeg};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Home,
    Cours,
    Lesson,
    Lab,
    Career,
    Session,
    Atelier,
    Repair,
    About,
    Settings,
}

#[component]
pub fn App() -> impl IntoView {
    let progress = RwSignal::new(load_progress());
    let screen = RwSignal::new(Screen::Home);
    let lesson_id = RwSignal::new(String::from("bases-01"));
    let case_id = RwSignal::new(String::from("nwr-001"));
    let session = RwSignal::new(None::<Session>);
    let in_session = RwSignal::new(false);
    let lang = Signal::derive(move || progress.get().lang);

    spawn_interval(50, move || {
        session.update(|slot| {
            if let Some(s) = slot {
                s.tick(0.05);
            }
        });
    });
    spawn_interval(1000, move || {
        spawn_local(async move {
            if let Some(saved) = load_tauri_save().await {
                progress.update(|p| p.merge(&saved));
            }
        });
    });

    let persist = move || save_progress(&progress.get_untracked());
    spawn_local(async move {
        if let Some(saved) = load_tauri_save().await {
            progress.update(|p| p.merge(&saved));
        }
    });

    view! {
        <div class="app">
            <header class="top">
                <div class="brand">
                    {owl()}
                    <div>
                        <h1>"EastSideRepair"</h1>
                        <small>"INTERCHOUETTE · ITC"</small>
                    </div>
                </div>
                <nav class="nav">
                    <button class:active=move || screen.get() == Screen::Home on:click=move |_| screen.set(Screen::Home)>{move || t(lang.get(), "Accueil", "Home")}</button>
                    <button class:active=move || matches!(screen.get(), Screen::Cours | Screen::Lesson) on:click=move |_| screen.set(Screen::Cours)>{move || t(lang.get(), "Cours", "Lessons")}</button>
                    <button class:active=move || screen.get() == Screen::Lab on:click=move |_| screen.set(Screen::Lab)>{move || t(lang.get(), "Labo", "Lab")}</button>
                    <button class:active=move || screen.get() == Screen::Career on:click=move |_| screen.set(Screen::Career)>{move || t(lang.get(), "Carrière", "Career")}</button>
                    <button class:active=move || matches!(screen.get(), Screen::Atelier | Screen::Repair) on:click=move |_| screen.set(Screen::Atelier)>{move || t(lang.get(), "Atelier", "Workshop")}</button>
                    <button class:active=move || screen.get() == Screen::About on:click=move |_| screen.set(Screen::About)>{move || t(lang.get(), "À propos", "About")}</button>
                    <button class:active=move || screen.get() == Screen::Settings on:click=move |_| screen.set(Screen::Settings)>{move || t(lang.get(), "Réglages", "Settings")}</button>
                    <button class="ghost" on:click=move |_| {
                        progress.update(|p| p.lang = p.lang.toggle());
                        persist();
                    }>{move || lang.get().code().to_uppercase()}</button>
                </nav>
            </header>
            <main>
                {move || match screen.get() {
                    Screen::Home => home_view(progress, screen, lang).into_any(),
                    Screen::Cours => cours_view(progress, screen, lesson_id, lang).into_any(),
                    Screen::Lesson => lesson_view(progress, screen, lesson_id, case_id, session, lang, persist, in_session).into_any(),
                    Screen::Lab => lab_view(lang).into_any(),
                    Screen::Career => career_view(progress, lang, persist).into_any(),
                    Screen::Session => session_view(progress, screen, lesson_id, case_id, session, lang, persist, in_session).into_any(),
                    Screen::Atelier => atelier_view(progress, screen, case_id, session, lang).into_any(),
                    Screen::Repair => repair_view(progress, screen, session, lang, persist, in_session).into_any(),
                    Screen::About => about_view(lang).into_any(),
                    Screen::Settings => settings_view(progress, lang, persist).into_any(),
                }}
            </main>
            {move || progress.get().badge_queue.first().cloned().map(|badge| {
                let label = badge_label(&badge, lang.get());
                view! {
                    <div class="badge-popup">
                        <strong>{t(lang.get(), "Badge", "Badge")}</strong>
                        <p>{label}</p>
                        <button class="primary" on:click=move |_| {
                            progress.update(|p| { let _ = p.take_badge_popup(); });
                            persist();
                        }>{t(lang.get(), "Continuer", "Continue")}</button>
                    </div>
                }
            })}
            <footer>
                <span>{move || format!("EastSideRepair · {} ({})", esr_core::BRAND, esr_core::BRAND_SHORT)}</span>
                <span>{move || format!("XP {} · niv. {}", progress.get().xp, progress.get().level())}</span>
            </footer>
        </div>
    }
}

fn owl() -> impl IntoView {
    view! {
        <svg class="owl" viewBox="0 0 64 64" aria-hidden="true">
            <circle cx="32" cy="34" r="22" fill="#121a2b"></circle>
            <circle cx="24" cy="30" r="8" fill="#f4e7c5"></circle>
            <circle cx="40" cy="30" r="8" fill="#f4e7c5"></circle>
            <circle cx="24" cy="30" r="3.5" fill="#111"></circle>
            <circle cx="40" cy="30" r="3.5" fill="#111"></circle>
            <path d="M32 36 l-5 8 h10 z" fill="#ffb703"></path>
            <path d="M14 18 l10 8 M50 18 l-10 8" stroke="#ff4d6d" stroke-width="3"></path>
        </svg>
    }
}

fn home_view(
    progress: RwSignal<Progress>,
    screen: RwSignal<Screen>,
    lang: Signal<Lang>,
) -> impl IntoView {
    view! {
        <section class="hero">
            <div class="card">
                <h2>{move || t(lang.get(), "Répare des GPU. Sans fumée de plomb.", "Repair GPUs. No lead fumes.")}</h2>
                <p class="muted">{move || t(lang.get(),
                    "Cours d'abord, puis l'atelier. Chaque carte a un vrai défaut : court, rail mort, BGA fissuré, BIOS. Mesure, injecte, chauffe avec prudence.",
                    "Lessons first, then the workshop. Each board has a real fault: short, dead rail, cracked BGA, BIOS. Measure, inject, heat with care.")}</p>
                <p>
                    <button class="primary" on:click=move |_| screen.set(Screen::Session)>{move || t(lang.get(), "Séance du dimanche", "Sunday session")}</button>
                    " "
                    <button class="ghost" on:click=move |_| screen.set(Screen::Cours)>{move || t(lang.get(), "Commencer le cours", "Start the course")}</button>
                    " "
                    <button class="ghost" on:click=move |_| screen.set(Screen::Atelier)>{move || t(lang.get(), "Entrer à l'atelier", "Enter the workshop")}</button>
                </p>
                <p class="muted">{move || format!("{} · XP {}", t(lang.get(), "Progression", "Progress"), progress.get().xp)}</p>
                {move || {
                    let done = progress.get().sessions_done.clone();
                    (!done.is_empty()).then(|| view! {
                        <p class="ok">{format!("{} : {}", t(lang.get(), "Séance enregistrée", "Session recorded"), done.join(", "))}</p>
                    })
                }}
            </div>
            <div class="card">
                <h2>{move || t(lang.get(), "Succès", "Achievements")}</h2>
                {move || {
                    let p = progress.get();
                    let items = [
                        ("first-lesson", "Première leçon", "First lesson"),
                        ("day2", "Jour 2 validé", "Day 2 cleared"),
                        ("first-repair", "Première réparation", "First repair"),
                        ("five-repairs", "Cinq cartes sauvées", "Five boards saved"),
                        ("bench-tech", "Tech d'établi", "Bench tech"),
                    ];
                    items.into_iter().map(|(id, fr, en)| {
                        let done = p.achievements.iter().any(|a| a == id);
                        view! { <p><span class=if done { "badge done" } else { "badge lock" }>{if done { "OK" } else { "…" }}</span> " " {t(lang.get(), fr, en)}</p> }
                    }).collect_view()
                }}
            </div>
        </section>
    }
}

fn cours_view(
    progress: RwSignal<Progress>,
    screen: RwSignal<Screen>,
    lesson_id: RwSignal<String>,
    lang: Signal<Lang>,
) -> impl IntoView {
    view! {
        <div class="card">
            <h2>{move || t(lang.get(), "Cours — bases, puis jour 1 et 2", "Lessons — basics, then days 1 and 2")}</h2>
            <p class="muted">{move || t(lang.get(),
                "Piste de rattrapage physique-chimie, puis le plan 12 mois. Les leçons suivantes sont des jalons.",
                "Remedial physics-chemistry track, then the 12-month plan. Later lessons are milestones.")}</p>
            <div class="grid cards">
                {move || {
                    let p = progress.get();
                    lessons().into_iter().map(|lesson| {
                        let unlocked = lesson_unlocked(&p, &lesson.id, &lesson.requires);
                        let done = p.lesson_done(&lesson.id);
                        let id = lesson.id.clone();
                        view! {
                            <button class="tile" disabled=!unlocked || lesson.stub on:click={
                                let id = id.clone();
                                move |_| {
                                    lesson_id.set(id.clone());
                                    screen.set(Screen::Lesson);
                                }
                            }>
                                <span class=if done { "badge done" } else if unlocked { "badge" } else { "badge lock" }>
                                    {if lesson.stub { "…" } else if done { "OK" } else if unlocked { "GO" } else { "LOCK" }}
                                </span>
                                <h3>{lesson.title.get(lang.get()).to_string()}</h3>
                                <p class="muted">{format!("{} min · {}", lesson.minutes, lesson.track)}</p>
                            </button>
                        }
                    }).collect_view()
                }}
            </div>
        </div>
    }
}

#[allow(clippy::too_many_arguments)]
fn lesson_view(
    progress: RwSignal<Progress>,
    screen: RwSignal<Screen>,
    lesson_id: RwSignal<String>,
    case_id: RwSignal<String>,
    session: RwSignal<Option<Session>>,
    lang: Signal<Lang>,
    persist: impl Fn() + Copy + Send + 'static,
    in_session: RwSignal<bool>,
) -> impl IntoView {
    let qcm_idx = RwSignal::new(0usize);
    let qcm_ok = RwSignal::new(true);
    let qcm_done = RwSignal::new(false);
    let qcm_locked = RwSignal::new(false);
    let feedback = RwSignal::new(String::new());
    let td_show = RwSignal::new(Vec::<bool>::new());

    view! {
        <div class="card">
            {move || {
                let id = lesson_id.get();
                let Some(lesson) = esr_core::lesson_by_id(&id) else {
                    return view! { <p>"?"</p> }.into_any();
                };
                let l = lang.get();
                if lesson.qcm.is_empty() {
                    qcm_done.set(true);
                }
                if td_show.get().len() != lesson.td.len() {
                    td_show.set(vec![false; lesson.td.len()]);
                }
                let lecture = if l == Lang::Fr { lesson.lecture_fr.clone() } else { lesson.lecture_en.clone() };
                view! {
                    <button class="ghost" on:click=move |_| {
                        if in_session.get() {
                            screen.set(Screen::Session);
                        } else {
                            screen.set(Screen::Cours);
                        }
                    }>{if in_session.get() { t(l, "← Séance", "← Session") } else { t(l, "← Cours", "← Lessons") }}</button>
                    <h2>{lesson.title.get(l).to_string()}</h2>
                    {if !lesson.qcm.is_empty() && !qcm_done.get() {
                        let item = lesson.qcm[qcm_idx.get().min(lesson.qcm.len()-1)].clone();
                        let q_index = qcm_idx.get();
                        let total = lesson.qcm.len();
                        let lesson_key = lesson.id.clone();
                        view! {
                            <h3>{t(l, "QCM de rappel", "Recall quiz")}</h3>
                            <p class="muted">{format!("{} {} / {}", t(l, "Question", "Question"), q_index + 1, total)}</p>
                            <p>{item.prompt.get(l).to_string()}</p>
                            <div class="qcm">
                                {item.choices.iter().enumerate().map(|(i, c)| {
                                    let answer = item.answer;
                                    let explain = item.explain.get(l).to_string();
                                    let key = format!("{}:{}", lesson_key, q_index);
                                    view! {
                                        <button class="ghost" on:click=move |_| {
                                            if qcm_locked.get() {
                                                return;
                                            }
                                            if i == answer {
                                                qcm_ok.set(true);
                                                qcm_locked.set(true);
                                                let gained = progress.try_update(|p| p.award_qcm(&key, 10)).unwrap_or(false);
                                                persist();
                                                let xp_note = if gained {
                                                    t(l, " +10 XP", " +10 XP")
                                                } else {
                                                    ""
                                                };
                                                feedback.set(format!("{}{}", explain.clone(), xp_note));
                                            } else {
                                                qcm_ok.set(false);
                                                feedback.set(t(l, "Pas encore. Relis et réessaie.", "Not yet. Read again and retry.").into());
                                            }
                                        }>{c.get(l).to_string()}</button>
                                    }
                                }).collect_view()}
                            </div>
                            <p class=if qcm_ok.get() { "ok" } else { "bad" }>{feedback.get()}</p>
                            {qcm_locked.get().then(|| view! {
                                <button class="primary" on:click=move |_| {
                                    let next = qcm_idx.get() + 1;
                                    qcm_locked.set(false);
                                    feedback.set(String::new());
                                    qcm_ok.set(true);
                                    if next >= total {
                                        qcm_done.set(true);
                                    } else {
                                        qcm_idx.set(next);
                                    }
                                }>{t(l, "Question suivante", "Next question")}</button>
                            })}
                        }.into_any()
                    } else {
                        view! {
                            {lesson_figures(&lesson.id, l)}
                            <div class="lesson-body">{lecture_view(&lecture)}</div>
                            <h3>{t(l, "TD", "Exercises")}</h3>
                            {lesson.td.iter().enumerate().map(|(i, td)| {
                                let answer = td.answer.get(l).to_string();
                                let hint = td.hint.get(l).to_string();
                                view! {
                                    <div class="card">
                                        <p>{td.prompt.get(l).to_string()}</p>
                                        <button class="ghost" on:click=move |_| {
                                            td_show.update(|v| { if let Some(s) = v.get_mut(i) { *s = true; } });
                                        }>{t(l, "Voir la réponse", "Show answer")}</button>
                                        {move || td_show.get().get(i).copied().unwrap_or(false).then(|| view! {
                                            <p class="ok">{answer.clone()}</p>
                                            <p class="muted">{hint.clone()}</p>
                                        })}
                                    </div>
                                }
                            }).collect_view()}
                            <p><strong>{t(l, "Récap : ", "Recap: ")}</strong>{lesson.recap.get(l).to_string()}</p>
                            {drill_for(&lesson.id).map(|(drill_id, fr, en)| view! {
                                <div class="card">
                                    <h3>{t(l, "Mini-exercice établi", "Bench mini-exercise")}</h3>
                                    <p>{t(l, fr, en)}</p>
                                    <button class="primary" on:click=move |_| {
                                        open_case_or_bench(drill_id, progress, screen, case_id, session);
                                    }>{t(l, "Ouvrir l'exercice", "Open the exercise")}</button>
                                </div>
                            })}
                            <button class="primary" on:click={
                                let lid = lesson.id.clone();
                                let xp = lesson.xp;
                                move |_| {
                                    progress.update(|p| p.complete_lesson(&lid, xp));
                                    persist();
                                    if in_session.get() {
                                        screen.set(Screen::Session);
                                    } else {
                                        screen.set(Screen::Cours);
                                    }
                                }
                            }>{t(l, "Leçon terminée", "Lesson complete")}</button>
                        }.into_any()
                    }}
                }.into_any()
            }}
        </div>
    }
}

fn lecture_view(lecture: &str) -> impl IntoView {
    let blocks: Vec<String> = lecture
        .replace("**", "")
        .split('\n')
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect();
    blocks
        .into_iter()
        .map(|line| {
            if line.contains('=') || line.contains('×') {
                view! { <p class="math">{line}</p> }.into_any()
            } else {
                view! { <p>{line}</p> }.into_any()
            }
        })
        .collect_view()
}

fn lesson_figures(id: &str, lang: Lang) -> AnyView {
    match id {
        "day-01" => view! {
            <div class="diagrams">
                <figure class="diagram">
                    <svg viewBox="0 0 320 150" role="img">
                        <rect x="8" y="18" width="70" height="46" rx="4" fill="#1b2836" stroke="#99eeff"/>
                        <text x="18" y="46" fill="#99eeff" font-size="12">{t(lang, "Pression", "Pressure")}</text>
                        <path d="M86 40 H150" stroke="#f9a894" stroke-width="6"/>
                        <polygon points="150,32 168,40 150,48" fill="#f9a894"/>
                        <text x="96" y="28" fill="#f9a894" font-size="11">{t(lang, "Débit", "Flow")}</text>
                        <rect x="176" y="28" width="54" height="24" fill="#243044" stroke="#d4b15a"/>
                        <text x="182" y="44" fill="#d4b15a" font-size="11">{t(lang, "Étroit", "Narrow")}</text>
                        <path d="M238 40 H300" stroke="#88ff88" stroke-width="3"/>
                        <text x="16" y="96" fill="#f3efe6" font-size="12">"U = "{t(lang, "pression", "pressure")}</text>
                        <text x="16" y="116" fill="#f3efe6" font-size="12">"I = "{t(lang, "débit", "flow")}</text>
                        <text x="16" y="136" fill="#f3efe6" font-size="12">"R = "{t(lang, "tuyau étroit", "narrow pipe")}</text>
                    </svg>
                    <figcaption>{t(lang, "Analogie du circuit d'eau", "Water-circuit analogy")}</figcaption>
                </figure>
                <figure class="diagram">
                    <svg viewBox="0 0 320 150" role="img">
                        <path d="M40 40 H120 V110 H40 Z" fill="none" stroke="#99eeff" stroke-width="3"/>
                        <path d="M52 62 H78 M58 74 H72" stroke="#f9a894" stroke-width="3"/>
                        <text x="48" y="132" fill="#f9a894" font-size="11">"12 V"</text>
                        <rect x="150" y="28" width="70" height="24" fill="none" stroke="#d4b15a" stroke-width="3"/>
                        <text x="168" y="45" fill="#d4b15a" font-size="12">"R"</text>
                        <circle cx="250" cy="75" r="22" fill="none" stroke="#88ff88" stroke-width="3"/>
                        <text x="242" y="80" fill="#88ff88" font-size="12">"A"</text>
                        <path d="M120 40 H150 M220 40 H250 V53 M250 97 V110 H120" fill="none" stroke="#99eeff" stroke-width="3"/>
                    </svg>
                    <figcaption>{t(lang, "Pile, résistance, ampèremètre", "Battery, resistor, ammeter")}</figcaption>
                </figure>
                <figure class="diagram">
                    <svg viewBox="0 0 220 150" role="img">
                        <polygon points="110,12 200,138 20,138" fill="#121a24" stroke="#99eeff" stroke-width="3"/>
                        <line x1="48" y1="92" x2="172" y2="92" stroke="#99eeff" stroke-width="2"/>
                        <line x1="110" y1="92" x2="110" y2="138" stroke="#99eeff" stroke-width="2"/>
                        <text x="102" y="78" fill="#f9a894" font-size="22">"U"</text>
                        <text x="62" y="124" fill="#88ff88" font-size="22">"I"</text>
                        <text x="138" y="124" fill="#d4b15a" font-size="22">"R"</text>
                    </svg>
                    <figcaption>{t(lang, "Triangle d'Ohm : U = R × I", "Ohm triangle: V = I × R")}</figcaption>
                </figure>
            </div>
            <div class="formula-row">
                <p class="math">"U = R × I"</p>
                <p class="math">"P = U × I"</p>
                <p class="math">
                    "I = "
                    <span class="frac"><span>"U"</span><span>"R"</span></span>
                </p>
            </div>
        }
        .into_any(),
        "day-03" | "day-04" | "day-05" | "day-06" | "day-07" => meter_figure(id, lang),
        "day-02" => view! {
            <div class="diagrams">
                <figure class="diagram">
                    <svg viewBox="0 0 320 120" role="img">
                        <path d="M20 60 H70" stroke="#99eeff" stroke-width="3"/>
                        <rect x="70" y="46" width="60" height="28" fill="none" stroke="#d4b15a" stroke-width="3"/>
                        <path d="M130 60 H170" stroke="#99eeff" stroke-width="3"/>
                        <rect x="170" y="46" width="60" height="28" fill="none" stroke="#d4b15a" stroke-width="3"/>
                        <path d="M230 60 H300" stroke="#99eeff" stroke-width="3"/>
                        <text x="82" y="40" fill="#d4b15a" font-size="12">"R1"</text>
                        <text x="182" y="40" fill="#d4b15a" font-size="12">"R2"</text>
                        <text x="20" y="100" fill="#f3efe6" font-size="12">"Rtot = R1 + R2"</text>
                    </svg>
                    <figcaption>{t(lang, "Série : le courant est le même", "Series: same current")}</figcaption>
                </figure>
                <figure class="diagram">
                    <svg viewBox="0 0 320 140" role="img">
                        <path d="M20 70 H70 V30 H250 V70 H300" fill="none" stroke="#99eeff" stroke-width="3"/>
                        <path d="M70 70 V110 H250 V70" fill="none" stroke="#99eeff" stroke-width="3"/>
                        <rect x="130" y="16" width="60" height="28" fill="none" stroke="#d4b15a" stroke-width="3"/>
                        <rect x="130" y="96" width="60" height="28" fill="none" stroke="#d4b15a" stroke-width="3"/>
                        <text x="142" y="35" fill="#d4b15a" font-size="12">"R1"</text>
                        <text x="142" y="115" fill="#d4b15a" font-size="12">"R2"</text>
                    </svg>
                    <figcaption>{t(lang, "Parallèle : la tension est la même", "Parallel: same voltage")}</figcaption>
                </figure>
            </div>
            <div class="formula-row">
                <p class="math">"Rtot = R1 + R2"</p>
                <p class="math">
                    <span class="frac"><span>"1"</span><span>"Rtot"</span></span>
                    " = "
                    <span class="frac"><span>"1"</span><span>"R1"</span></span>
                    " + "
                    <span class="frac"><span>"1"</span><span>"R2"</span></span>
                </p>
            </div>
        }
        .into_any(),
        _ => view! { <span></span> }.into_any(),
    }
}

fn drill_for(lesson_id: &str) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match lesson_id {
        "day-01" | "day-02" => (
            "niveau-0",
            "Mesure la résistance R0 hors tension. Règle l'alimentation à 12 V. Calcule I = U / R. Si R0 vaut 4 Ω, le courant attendu est 3 A.",
            "Measure resistor R0 with power off. Set the supply to 12 V. Compute I = V / R. If R0 is 4 Ω, the expected current is 3 A.",
        ),
        "day-03" => (
            "niveau-03",
            "Cadran Ω, carte hors tension, mesure R0. La valeur attendue est 4 Ω.",
            "Ω dial, board off, measure R0. The expected value is 4 Ω.",
        ),
        "day-04" => (
            "niveau-04",
            "Mesure R0 hors tension. Ne mesure pas une résistance pendant une injection.",
            "Measure R0 with power off. Do not measure resistance during injection.",
        ),
        "day-05" => (
            "niveau-05",
            "Mesure RN1. La valeur attendue est 360 Ω.",
            "Measure RN1. The expected value is 360 Ω.",
        ),
        "day-06" => (
            "niveau-06",
            "Mesure R0, règle 12 V, calcule P = U × I. Avec 4 Ω, P = 36 W.",
            "Measure R0, set 12 V, compute P = V × I. With 4 Ω, P = 36 W.",
        ),
        "day-07" => (
            "niveau-07",
            "Mesure J12 hors tension. Environ 0,2 Ω : le rail 12 V est en court.",
            "Measure J12 with power off. About 0.2 Ω: the 12 V rail is shorted.",
        ),
        _ => return None,
    })
}

fn meter_figure(id: &str, lang: Lang) -> AnyView {
    let caption = match id {
        "day-03" => t(lang, "Cadrans Ω, diode, V", "Dials Ω, diode, V"),
        "day-04" => t(lang, "Hors tension pour les ohms", "Power off for ohms"),
        "day-05" => t(lang, "Anneaux et code CMS", "Bands and SMD code"),
        "day-06" => t(
            lang,
            "Chute de tension et puissance",
            "Voltage drop and power",
        ),
        _ => t(
            lang,
            "Rail 12 V vu comme une résistance",
            "12 V rail seen as a resistor",
        ),
    };
    view! {
        <div class="diagrams">
            <figure class="diagram">
                <svg viewBox="0 0 320 140" role="img">
                    <rect x="16" y="24" width="120" height="70" rx="6" fill="#102018" stroke="#88ff88"/>
                    <text x="36" y="66" fill="#88ff88" font-size="22">"4.0 Ω"</text>
                    <circle cx="220" cy="60" r="28" fill="#1a140c" stroke="#d4b15a" stroke-width="3"/>
                    <line x1="220" y1="60" x2="238" y2="42" stroke="#f9a894" stroke-width="3"/>
                    <text x="176" y="112" fill="#f3efe6" font-size="12">{caption}</text>
                </svg>
                <figcaption>{caption}</figcaption>
            </figure>
        </div>
    }
    .into_any()
}

fn badge_label(id: &str, lang: Lang) -> &'static str {
    match id {
        "cool-hands" => t(lang, "Jamais de surchauffe", "Never overheated"),
        "inject-stop" => t(
            lang,
            "Injection toujours coupée",
            "Injection always stopped",
        ),
        "flux-first" => t(
            lang,
            "Flux posé avant de chauffer",
            "Flux applied before heat",
        ),
        _ => t(lang, "Nouveau badge", "New badge"),
    }
}

fn career_view(
    progress: RwSignal<Progress>,
    lang: Signal<Lang>,
    persist: impl Fn() + Copy + Send + 'static,
) -> impl IntoView {
    view! {
        <div class="card">
            <h2>{move || t(lang.get(), "Carte de carrière", "Career map")}</h2>
            <p class="muted">{move || format!("{} : {}", t(lang.get(), "Rang", "Rank"), rank_label(esr_core::career_rank(&progress.get()), lang.get()))}</p>
            <div class="career">
                {["apprenti", "technicien", "reparateur", "maitre-bga"].into_iter().map(|rank| {
                    let current = esr_core::career_rank(&progress.get()) == rank;
                    view! {
                        <div class=if current { "career-step current" } else { "career-step" }>
                            <strong>{rank_label(rank, lang.get())}</strong>
                        </div>
                    }
                }).collect_view()}
            </div>
            <p>{move || t(lang.get(),
                "Les cas s'ouvrent quand leurs leçons sont faites. Le jeu libre ignore ces verrous.",
                "Cases open when their lessons are done. Free play ignores those locks.")}</p>
            <label>
                <input type="checkbox" prop:checked=move || progress.get().free_play
                    on:change=move |e| {
                        let checked = event_target_checked(&e);
                        progress.update(|p| p.free_play = checked);
                        persist();
                    } />
                " "
                {move || t(lang.get(), "Jeu libre", "Free play")}
            </label>
        </div>
    }
}

fn rank_label(rank: &str, lang: Lang) -> &'static str {
    match rank {
        "technicien" => t(lang, "Technicien", "Technician"),
        "reparateur" => t(lang, "Réparateur", "Repairer"),
        "maitre-bga" => t(lang, "Maître BGA", "BGA master"),
        _ => t(lang, "Apprenti", "Apprentice"),
    }
}

fn sunday_lesson(progress: &Progress) -> String {
    for id in ["bases-01", "bases-02", "bases-03"] {
        if !progress.lesson_done(id) {
            return id.into();
        }
    }
    if progress.sessions_done.is_empty() {
        return "day-01".into();
    }
    for id in [
        "day-01", "day-02", "day-03", "day-04", "day-05", "day-06", "day-07",
    ] {
        if !progress.lesson_done(id) {
            return id.into();
        }
    }
    "day-07".into()
}

fn open_case_or_bench(
    case: &str,
    progress: RwSignal<Progress>,
    screen: RwSignal<Screen>,
    case_id: RwSignal<String>,
    session: RwSignal<Option<Session>>,
) {
    let screens = progress.get_untracked().bench_screens.clamp(1, 3);
    if launch_native_bench(case, screens) {
        return;
    }
    if let Some(repair) = esr_core::case_by_id(case) {
        case_id.set(case.to_string());
        session.set(Some(Session::start(repair)));
        screen.set(Screen::Repair);
    } else {
        screen.set(Screen::Atelier);
    }
}

#[allow(clippy::too_many_arguments)]
fn session_view(
    progress: RwSignal<Progress>,
    screen: RwSignal<Screen>,
    lesson_id: RwSignal<String>,
    case_id_sig: RwSignal<String>,
    session: RwSignal<Option<Session>>,
    lang: Signal<Lang>,
    persist: impl Fn() + Copy + Send + 'static,
    in_session: RwSignal<bool>,
) -> impl IntoView {
    spawn_local(async move {
        if let Some(saved) = load_tauri_save().await {
            progress.update(|p| p.merge(&saved));
        }
    });
    view! {
        <div class="card">
            <h2>{move || t(lang.get(), "Séance du dimanche", "Sunday session")}</h2>
            <p>{move || t(lang.get(),
                "QCM, puis cours, puis TD, puis l'exercice d'établi, puis un cas.",
                "Quiz, then lecture, then exercises, then the bench drill, then one case.")}</p>
            {move || {
                let p = progress.get();
                let next = sunday_lesson(&p);
                let lesson_done = p.lesson_done(&next);
                let drill = drill_for(&next).map(|item| item.0);
                let case_id = cases()
                    .into_iter()
                    .find(|case| {
                        !case.id.starts_with("niveau-")
                            && case_unlocked(&p, &case.requires_lessons, &case.requires_cases)
                            && !p.case_done(&case.id)
                    })
                    .map(|case| case.id);
                let case_done = match case_id.as_deref() {
                    Some(id) => p.case_done(id),
                    None => true,
                };
                let ready = lesson_done && (next != "day-01" || case_done || p.case_done("nwr-001"));
                view! {
                    <p class="muted">{format!("{} · {}", next, drill.unwrap_or("—"))}</p>
                    <p>
                        <button class="primary" on:click={
                            let next = next.clone();
                            move |_| {
                                in_session.set(true);
                                lesson_id.set(next.clone());
                                screen.set(Screen::Lesson);
                            }
                        }>{if lesson_done { t(lang.get(), "Relire la leçon", "Review the lesson") } else { t(lang.get(), "Commencer la leçon", "Start the lesson") }}</button>
                    </p>
                    <p>
                        {drill.map(|drill| view! {
                            <button class="ghost" on:click=move |_| {
                                open_case_or_bench(drill, progress, screen, case_id_sig, session);
                            }>{t(lang.get(), "Ouvrir l'exercice d'établi", "Open the bench drill")}</button>
                        })}
                        " "
                        {case_id.clone().map(|open_id| view! {
                            <button class="ghost" on:click=move |_| {
                                open_case_or_bench(&open_id, progress, screen, case_id_sig, session);
                            }>{t(lang.get(), "Ouvrir le cas", "Open the case")}</button>
                        })}
                    </p>
                    {(!lesson_done).then(|| view! {
                        <p class="muted">{t(lang.get(), "Termine d'abord la leçon de la séance.", "Finish the session lesson first.")}</p>
                    })}
                    <button class="primary" disabled=!ready on:click={
                        let next = next.clone();
                        move |_| {
                            spawn_local({
                                let next = next.clone();
                                async move {
                                    if let Some(saved) = load_tauri_save().await {
                                        progress.update(|p| p.merge(&saved));
                                    }
                                    progress.update(|p| p.complete_session(&next));
                                    persist();
                                    in_session.set(false);
                                    screen.set(Screen::Home);
                                }
                            });
                        }
                    }>{t(lang.get(), "Séance terminée", "Session complete")}</button>
                    <p class="muted">{if case_done { "" } else { t(lang.get(), "Joue le cas juste après l'exercice.", "Play the case right after the drill.") }}</p>
                }
            }}
        </div>
    }
}

fn lab_view(lang: Signal<Lang>) -> impl IntoView {
    let volts = RwSignal::new(String::from("12"));
    let amps = RwSignal::new(String::new());
    let ohms = RwSignal::new(String::from("4"));
    let result = RwSignal::new(String::new());
    let meter = RwSignal::new(String::from("0.0 Ω"));
    let mode = RwSignal::new(MeterMode::Resistance);

    view! {
        <div class="lab">
            <div class="card">
                <h2>{move || t(lang.get(), "Simulateur loi d'Ohm", "Ohm's law simulator")}</h2>
                <p class="muted">{move || t(lang.get(), "Laisse une case vide : elle sera calculée.", "Leave one field empty: it will be solved.")}</p>
                <p>"U / V " <input prop:value=move || volts.get() on:input=move |e| volts.set(event_value(&e)) /></p>
                <p>"I / A " <input prop:value=move || amps.get() on:input=move |e| amps.set(event_value(&e)) /></p>
                <p>"R / Ω " <input prop:value=move || ohms.get() on:input=move |e| ohms.set(event_value(&e)) /></p>
                <button class="primary" on:click=move |_| {
                    let parse = |s: String| s.replace(',', ".").parse::<f64>().ok();
                    match solve_ohm(OhmTriple { volts: parse(volts.get()), amps: parse(amps.get()), ohms: parse(ohms.get()) }) {
                        Ok(sol) => result.set(format!("U={:.3} V   I={:.3} A   R={:.3} Ω   P={:.3} W", sol.volts, sol.amps, sol.ohms, sol.watts)),
                        Err(_) => result.set(t(lang.get(), "Il faut deux valeurs valides.", "Need two valid values.").into()),
                    }
                }>{move || t(lang.get(), "Calculer", "Solve")}</button>
                <p class="ok">{move || result.get()}</p>
            </div>
            <div class="card">
                <h2>{move || t(lang.get(), "Multimètre virtuel", "Virtual multimeter")}</h2>
                <div class="fish">
                    <div class="panel-title filter">"DMM"</div>
                    <SevenSeg text=Signal::derive(move || meter.get()) tone="#88ff88" />
                    <div class="mode-row">
                        <button class="ghost" on:click=move |_| { mode.set(MeterMode::Resistance); meter.set("850.0 Ω".into()); }>"Ω"</button>
                        <button class="ghost" on:click=move |_| { mode.set(MeterMode::Diode); meter.set("0.462 V".into()); }>"Diode"</button>
                        <button class="ghost" on:click=move |_| { mode.set(MeterMode::Voltage); meter.set("12.10 V".into()); }>"V"</button>
                    </div>
                </div>
                <p class="muted">{move || t(lang.get(),
                    "En atelier, le même geste : hors tension pour Ω et diode, sous tension pour les volts.",
                    "In the workshop, same habit: power off for Ω and diode, power on for volts.")}</p>
            </div>
        </div>
    }
}

fn atelier_view(
    progress: RwSignal<Progress>,
    screen: RwSignal<Screen>,
    case_id: RwSignal<String>,
    session: RwSignal<Option<Session>>,
    lang: Signal<Lang>,
) -> impl IntoView {
    view! {
        <div class="card">
            <h2>{move || t(lang.get(), "Atelier — Niveau 0, puis les cas NorthWestRepair", "Workshop — Level 0, then the NorthWestRepair cases")}</h2>
            <p class="muted">{move || t(lang.get(),
                "Jour 1 ouvre NWR-001. Ensuite chaque réparation débloque la suivante. L'établi 3D s'ouvre depuis l'application de bureau.",
                "Day 1 opens NWR-001. Then each repair unlocks the next. The 3D bench opens from the desktop app.")}</p>
            <div class="grid cards">
                {move || {
                    let p = progress.get();
                    cases().into_iter().map(|c| {
                        let unlocked = case_unlocked(&p, &c.requires_lessons, &c.requires_cases);
                        let done = p.case_done(&c.id);
                        let id = c.id.clone();
                        let gpu = gpu_catalog().into_iter().find(|g| g.id == c.gpu_id);
                        let gpu_name = gpu.map(|g| format!("{} {}", g.vendor, g.model)).unwrap_or_default();
                        view! {
                            <button class="tile" disabled=!unlocked on:click={
                                let id = id.clone();
                                move |_| {
                                    if let Some(case) = esr_core::case_by_id(&id) {
                                        case_id.set(id.clone());
                                        session.set(Some(Session::start(case)));
                                        screen.set(Screen::Repair);
                                    }
                                }
                            }>
                                <span class=if done { "badge done" } else if unlocked { "badge" } else { "badge lock" }>
                                    {if done { "OK" } else if unlocked { "CASE" } else { "LOCK" }}
                                </span>
                                <h3>{c.title.get(lang.get()).to_string()}</h3>
                                <p class="muted">{gpu_name}</p>
                            </button>
                        }
                    }).collect_view()
                }}
            </div>
            <h3>{move || t(lang.get(), "Parc de cartes", "Board gallery")}</h3>
            <div class="grid cards">
                {gpu_catalog().into_iter().map(|g| view! {
                    <div class="tile">
                        <h3>{format!("{} {}", g.vendor, g.model)}</h3>
                        <p class="muted">{format!("{} · {} W", g.year, g.tdp_w)}</p>
                    </div>
                }).collect_view()}
            </div>
        </div>
    }
}

fn repair_view(
    progress: RwSignal<Progress>,
    screen: RwSignal<Screen>,
    session: RwSignal<Option<Session>>,
    lang: Signal<Lang>,
    persist: impl Fn() + Copy + Send + 'static,
    in_session: RwSignal<bool>,
) -> impl IntoView {
    let hint = RwSignal::new(String::new());
    let tutor = RwSignal::new(String::new());

    let reading = Signal::derive(move || {
        session
            .get()
            .and_then(|s| s.last_reading)
            .unwrap_or_else(|| "----".into())
    });
    let amps = Signal::derive(move || session.get().map(|s| s.supply_amps()).unwrap_or(0.0));
    let hot_temp = Signal::derive(move || session.get().map(|s| s.hot_temp_c).unwrap_or(380.0));
    let hot_flow = Signal::derive(move || session.get().map(|s| s.hot_flow).unwrap_or(45.0));
    let iron_temp = Signal::derive(move || session.get().map(|s| s.iron_temp_c).unwrap_or(350.0));
    let inject_v = Signal::derive(move || session.get().map(|s| s.inject_volts).unwrap_or(1.0));
    let title = Signal::derive(move || {
        let l = lang.get();
        session
            .get()
            .map(|s| s.case.title.get(l).to_string())
            .unwrap_or_default()
    });
    let goal = Signal::derive(move || {
        let l = lang.get();
        session
            .get()
            .map(|s| s.case.goal.get(l).to_string())
            .unwrap_or_default()
    });
    let ticket = Signal::derive(move || {
        let l = lang.get();
        session
            .get()
            .map(|s| s.case.ticket.get(l).to_string())
            .unwrap_or_default()
    });
    let score = Signal::derive(move || session.get().map(|s| s.score).unwrap_or(0));
    let powered = Signal::derive(move || session.get().map(|s| s.powered).unwrap_or(false));
    let selected_temp = Signal::derive(move || {
        session.get().and_then(|s| {
            s.selected
                .as_ref()
                .map(|id| format!("{id} · {:.0} °C", s.temp_of(id)))
        })
    });
    let log_lines = Signal::derive(move || {
        let l = lang.get();
        session
            .get()
            .map(|s| {
                s.log
                    .iter()
                    .rev()
                    .take(10)
                    .map(|line| {
                        let text = if l == Lang::Fr {
                            line.fr.clone()
                        } else {
                            line.en.clone()
                        };
                        (line.kind.clone(), text)
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    });

    view! {
        <div class="goalbar">
            <strong>{move || title.get()}</strong>
            <div class="muted">{move || ticket.get()}</div>
            <div>{move || goal.get()}</div>
            <div>{move || format!("{} {}", t(lang.get(), "Score", "Score"), score.get())}</div>
        </div>
        <div class="hud">
            <button class="ghost" on:click=move |_| {
                if in_session.get() {
                    screen.set(Screen::Session);
                } else {
                    screen.set(Screen::Atelier);
                }
            }>{move || t(lang.get(), "Quitter", "Leave")}</button>
            <label class="muted">
                {move || t(lang.get(), "Écrans de l'établi", "Bench screens")}
                <select
                    prop:value=move || progress.get().bench_screens.to_string()
                    on:change=move |e| {
                        let value = event_target_value(&e).parse::<u8>().unwrap_or(1).clamp(1, 3);
                        progress.update(|p| p.bench_screens = value);
                        persist();
                    }
                >
                    <option value="1">"1"</option>
                    <option value="2">"2"</option>
                    <option value="3">"3"</option>
                </select>
            </label>
            <button class="primary" on:click=move |_| {
                let id = session.get_untracked().map(|s| s.case.id.clone()).unwrap_or_default();
                let screens = progress.get_untracked().bench_screens.clamp(1, 3);
                if !launch_native_bench(&id, screens) {
                    hint.set(t(lang.get(),
                        "L'établi 3D Makepad s'ouvre depuis l'application Tauri. Dans le navigateur, l'établi 2D ci-dessous reste jouable.",
                        "The Makepad 3D bench opens from the Tauri app. In the browser, the 2D bench below stays playable.").into());
                }
            }>{move || t(lang.get(), "Ouvrir l'établi 3D", "Open the 3D bench")}</button>
            <button class="ghost" on:click=move |_| session.update(|slot| { if let Some(s) = slot { s.flip(); } })>{move || t(lang.get(), "Retourner la carte", "Flip board")}</button>
            <button class="ghost" on:click=move |_| session.update(|slot| { if let Some(s) = slot { s.remove_shroud(); } })>{move || t(lang.get(), "Retirer le carénage", "Remove shroud")}</button>
            <button class="ghost" on:click=move |_| session.update(|slot| { if let Some(s) = slot { s.overlay = !s.overlay; } })>{move || t(lang.get(), "Overlay schéma", "Schematic overlay")}</button>
            <button class=move || if powered.get() { "danger" } else { "primary" } on:click=move |_| session.update(|slot| { if let Some(s) = slot { s.toggle_power(); } })>
                {move || if powered.get() { t(lang.get(), "Couper l'alim", "Power off") } else { t(lang.get(), "Mise sous tension", "Power on") }}
            </button>
            <button class="ghost" on:click=move |_| session.update(|slot| { if let Some(s) = slot { s.stop_inject(); } })>{move || t(lang.get(), "Stop injection", "Stop injection")}</button>
            <button class="ghost" on:click=move |_| {
                let l = lang.get();
                session.update(|slot| {
                    if let Some(s) = slot {
                        hint.set(s.use_hint().get(l).to_string());
                    }
                });
            }>{move || t(lang.get(), "Indice", "Hint")}</button>
            <button class="ghost" on:click=move |_| ask_tutor(progress, session, lang, tutor)>{move || t(lang.get(), "Tuteur IA", "AI tutor")}</button>
        </div>
        {move || (!hint.get().is_empty()).then(|| view! { <p class="ok">{hint.get()}</p> })}
        {move || (!tutor.get().is_empty()).then(|| view! { <p class="muted">{tutor.get()}</p> })}
        <div class="bench">
            <div class="fish tools">
                <div class="panel-title fx">"TOOLS"</div>
                {tool_btn(session, Tool::Inspect, lang, "Inspecter", "Inspect")}
                {tool_btn(session, Tool::Multimeter, lang, "Multimètre", "Multimeter")}
                {tool_btn(session, Tool::BenchPsu, lang, "Alim de labo", "Bench PSU")}
                {tool_btn(session, Tool::Thermal, lang, "Caméra thermique", "Thermal camera")}
                {tool_btn(session, Tool::Microscope, lang, "Microscope", "Microscope")}
                {tool_btn(session, Tool::Flux, lang, "Flux", "Flux")}
                {tool_btn(session, Tool::Iron, lang, "Fer à souder", "Soldering iron")}
                {tool_btn(session, Tool::HotAir, lang, "Air chaud", "Hot air")}
                {tool_btn(session, Tool::Tweezers, lang, "Pince", "Tweezers")}
                {tool_btn(session, Tool::Spare, lang, "Pièce neuve", "New part")}
                {tool_btn(session, Tool::Reflow, lang, "Reflow GPU", "GPU reflow")}
                {tool_btn(session, Tool::Reball, lang, "Reball", "Reball")}
                {tool_btn(session, Tool::BiosClip, lang, "Clip BIOS", "BIOS clip")}
            </div>
            <div class="board-wrap">
                <BoardCanvas session=session />
            </div>
            <div class="sidepanel">
                <div class="fish">
                    <div class="panel-title filter">"MULTIMETER"</div>
                    <SevenSeg text=reading tone="#88ff88" />
                    <div class="mode-row">
                        <button class="ghost" on:click=move |_| session.update(|slot| { if let Some(s) = slot { s.meter_mode = MeterMode::Resistance; } })>"Ω"</button>
                        <button class="ghost" on:click=move |_| session.update(|slot| { if let Some(s) = slot { s.meter_mode = MeterMode::Diode; } })>"Diode"</button>
                        <button class="ghost" on:click=move |_| session.update(|slot| { if let Some(s) = slot { s.meter_mode = MeterMode::Voltage; } })>"V"</button>
                    </div>
                </div>
                <div class="fish">
                    <div class="panel-title osc">"BENCH PSU"</div>
                    <Ammeter amps=amps max=10.0 />
                    <div class="deck">
                        <Knob
                            label=Signal::derive(move || t(lang.get(), "Tension", "Voltage").to_string())
                            value=inject_v min=0.5 max=12.0 unit="V" accent="#ff99cc"
                            on_change=Callback::new(move |v| session.update(|slot| { if let Some(s) = slot { s.inject_volts = v; } }))
                        />
                        <Knob
                            label=Signal::derive(move || "I lim".to_string())
                            value=Signal::derive(move || session.get().map(|s| s.inject_limit_a).unwrap_or(2.0))
                            min=0.5 max=5.0 unit="A" accent="#ff99cc"
                            on_change=Callback::new(move |v| session.update(|slot| { if let Some(s) = slot { s.inject_limit_a = v; } }))
                        />
                    </div>
                </div>
                <div class="fish">
                    <div class="panel-title env">"HOT AIR / IRON"</div>
                    <div class="deck">
                        <Knob
                            label=Signal::derive(move || t(lang.get(), "Air °C", "Air °C").to_string())
                            value=hot_temp min=180.0 max=500.0 unit="°" accent="#f9a894"
                            on_change=Callback::new(move |v| session.update(|slot| { if let Some(s) = slot { s.hot_temp_c = v; } }))
                        />
                        <Knob
                            label=Signal::derive(move || t(lang.get(), "Débit", "Flow").to_string())
                            value=hot_flow min=10.0 max=100.0 unit="%" accent="#f9a894"
                            on_change=Callback::new(move |v| session.update(|slot| { if let Some(s) = slot { s.hot_flow = v; } }))
                        />
                        <Knob
                            label=Signal::derive(move || t(lang.get(), "Fer", "Iron").to_string())
                            value=iron_temp min=250.0 max=450.0 unit="°" accent="#99eeff"
                            on_change=Callback::new(move |v| session.update(|slot| { if let Some(s) = slot { s.iron_temp_c = v; } }))
                        />
                    </div>
                    <button class="heat-btn"
                        on:pointerdown=move |_| session.update(|slot| { if let Some(s) = slot { s.start_heat(); } })
                        on:pointerup=move |_| session.update(|slot| { if let Some(s) = slot { s.stop_heat(); } })
                        on:pointerleave=move |_| session.update(|slot| { if let Some(s) = slot { s.stop_heat(); } })
                    >{move || t(lang.get(), "Maintenir pour chauffer", "Hold to heat")}</button>
                    <p class="muted">{move || selected_temp.get().unwrap_or_default()}</p>
                </div>
                <div class="log">
                    {move || log_lines.get().into_iter().map(|(kind, text)| view! { <div class=kind>{text}</div> }).collect_view()}
                </div>
            </div>
        </div>
        {move || session.get().filter(|s| s.won).map(|s| {
            let l = lang.get();
            let debrief = s.case.debrief.get(l).to_string();
            let practices = s.case.practices.get(l).to_string();
            let stars = s.stars();
            let score = s.score;
            let cid = s.case.id.clone();
            view! {
                <div class="card">
                    <h2>{t(l, "Carte réparée", "Board repaired")}</h2>
                    <div class="stars">{ "★".repeat(stars as usize) }</div>
                    <p>{format!("Score {score}")}</p>
                    <p>{debrief}</p>
                    <p><strong>{t(l, "Bonnes pratiques", "Good practices")}</strong></p>
                    <p>{practices}</p>
                    <button class="primary" on:click=move |_| {
                        progress.update(|p| {
                            p.complete_case(&cid, score, stars);
                            if let Some(session) = session.get_untracked() {
                                p.note_practice(
                                    session.burned.is_empty(),
                                    !session.injecting,
                                    !session.flux.is_empty(),
                                );
                            }
                        });
                        persist();
                        if in_session.get() {
                            screen.set(Screen::Session);
                        } else {
                            screen.set(Screen::Atelier);
                        }
                    }>{t(l, "Encaisser et continuer", "Collect and continue")}</button>
                </div>
            }
        })}
    }
}

fn tool_btn(
    session: RwSignal<Option<Session>>,
    tool: Tool,
    lang: Signal<Lang>,
    fr: &'static str,
    en: &'static str,
) -> impl IntoView {
    view! {
        <button class="tool" class:active=move || session.get().map(|s| s.tool == tool).unwrap_or(false)
            on:click=move |_| session.update(|slot| { if let Some(s) = slot { s.set_tool(tool); } })>
            {move || t(lang.get(), fr, en)}
        </button>
    }
}

fn about_view(lang: Signal<Lang>) -> impl IntoView {
    view! {
        <div class="card">
            <h2>"EastSideRepair"</h2>
            <p>{move || t(lang.get(),
                "Jeu d'apprentissage : électronique puis réparation de cartes graphiques. Marque Interchouette (ITC).",
                "Learning game: electronics then graphics-card repair. Brand Interchouette (ITC).")}</p>
            <p class="muted">"Gregory · FR/EN · Tauri 2 + Leptos + Rust"</p>
        </div>
    }
}

fn settings_view(
    progress: RwSignal<Progress>,
    lang: Signal<Lang>,
    persist: impl Fn() + Copy + Send + 'static,
) -> impl IntoView {
    view! {
        <div class="card">
            <h2>{move || t(lang.get(), "Réglages", "Settings")}</h2>
            <p>
                <label>
                    <input type="checkbox" prop:checked=move || progress.get().tutor_enabled
                        on:change=move |e| {
                            let checked = event_target_checked(&e);
                            progress.update(|p| p.tutor_enabled = checked);
                            persist();
                        } />
                    " "
                    {move || t(lang.get(), "Activer le tuteur IA (désactivé par défaut)", "Enable AI tutor (off by default)")}
                </label>
            </p>
            <p>
                <label>
                    <input type="checkbox" prop:checked=move || progress.get().free_play
                        on:change=move |e| {
                            let checked = event_target_checked(&e);
                            progress.update(|p| p.free_play = checked);
                            persist();
                        } />
                    " "
                    {move || t(lang.get(), "Jeu libre", "Free play")}
                </label>
            </p>
            <p>
                <label>
                    {move || t(lang.get(), "Écrans de l'établi Makepad", "Makepad bench screens")}
                    <select
                        prop:value=move || progress.get().bench_screens.to_string()
                        on:change=move |e| {
                            let value = event_target_value(&e).parse::<u8>().unwrap_or(1).clamp(1, 3);
                            progress.update(|p| p.bench_screens = value);
                            persist();
                        }
                    >
                        <option value="1">{move || t(lang.get(), "1 écran", "1 screen")}</option>
                        <option value="2">{move || t(lang.get(), "2 écrans", "2 screens")}</option>
                        <option value="3">{move || t(lang.get(), "3 écrans", "3 screens")}</option>
                    </select>
                </label>
            </p>
            <p>
                {move || t(lang.get(), "URL Ollama / LLM", "Ollama / LLM URL")}
                <input prop:value=move || progress.get().tutor_url
                    on:input=move |e| {
                        progress.update(|p| p.tutor_url = event_value(&e));
                        persist();
                    } />
            </p>
        </div>
    }
}

fn ask_tutor(
    progress: RwSignal<Progress>,
    session: RwSignal<Option<Session>>,
    lang: Signal<Lang>,
    tutor: RwSignal<String>,
) {
    let p = progress.get();
    if !p.tutor_enabled {
        tutor.set(
            t(
                lang.get(),
                "Tuteur désactivé. Active-le dans Réglages.",
                "Tutor off. Enable it in Settings.",
            )
            .into(),
        );
        return;
    }
    let Some(s) = session.get() else {
        return;
    };
    let prompt = format!(
        "You are a GPU repair tutor. Case: {}. Hint without spoiling the full fix. Last reading: {:?}. Language: {}.",
        s.case.title.en,
        s.last_reading,
        lang.get().code()
    );
    let url = format!("{}/api/generate", p.tutor_url.trim_end_matches('/'));
    tutor.set(t(lang.get(), "Le tuteur réfléchit…", "Tutor thinking…").into());
    spawn_local(async move {
        match post_json(
            &url,
            &serde_json::json!({"model":"llama3","prompt": prompt, "stream": false}),
        )
        .await
        {
            Ok(text) => tutor.set(text),
            Err(err) => tutor.set(format!("Tutor: {err}")),
        }
    });
}

async fn post_json(url: &str, body: &serde_json::Value) -> Result<String, String> {
    let opts = web_sys::RequestInit::new();
    opts.set_method("POST");
    opts.set_mode(web_sys::RequestMode::Cors);
    opts.set_body(&wasm_bindgen::JsValue::from_str(&body.to_string()));
    let req = web_sys::Request::new_with_str_and_init(url, &opts).map_err(|e| format!("{e:?}"))?;
    req.headers()
        .set("Content-Type", "application/json")
        .map_err(|e| format!("{e:?}"))?;
    let win = web_sys::window().ok_or("no window")?;
    let resp_val = wasm_bindgen_futures::JsFuture::from(win.fetch_with_request(&req))
        .await
        .map_err(|e| format!("{e:?}"))?;
    let resp: web_sys::Response = resp_val.dyn_into().map_err(|e| format!("{e:?}"))?;
    let text = wasm_bindgen_futures::JsFuture::from(resp.text().map_err(|e| format!("{e:?}"))?)
        .await
        .map_err(|e| format!("{e:?}"))?;
    let raw = text.as_string().unwrap_or_default();
    if let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) {
        if let Some(r) = v.get("response").and_then(|x| x.as_str()) {
            return Ok(r.to_string());
        }
    }
    Ok(raw)
}

fn event_value(e: &leptos::ev::Event) -> String {
    event_target_value(e)
}

#[allow(dead_code)]
fn _keep_text(_: Text) {}

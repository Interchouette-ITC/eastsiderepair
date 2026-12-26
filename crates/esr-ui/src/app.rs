use esr_core::circuit::{trainer_measure, MultimeterMode, OhmCircuit, TrainerPad};
use esr_core::game::{Action, CaseOutcome, GameSession, Side, Tool};
use esr_core::lesson::{ExerciseKind, InteractiveWidget, Section, Track};
use esr_core::{load_bundled, Catalog, Lang, Progress};
use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

use crate::storage::{
    hash_route, load_ai, load_lang, load_progress, save_ai, save_lang, save_progress, set_hash,
    AiSettings,
};
use crate::strings::t;

#[derive(Clone)]
struct Store {
    catalog: Catalog,
    lang: RwSignal<Lang>,
    progress: RwSignal<Progress>,
    route: RwSignal<String>,
    ai: RwSignal<AiSettings>,
}

impl Store {
    fn go(&self, route: &str) {
        set_hash(route);
        self.route.set(route.to_string());
    }
}

#[component]
pub fn App() -> impl IntoView {
    let catalog = load_bundled().unwrap_or_default();
    let store = Store {
        catalog,
        lang: RwSignal::new(load_lang()),
        progress: RwSignal::new(load_progress()),
        route: RwSignal::new(hash_route()),
        ai: RwSignal::new(load_ai()),
    };
    provide_context(store.clone());

    let store_hash = store.clone();
    window_event_listener(leptos::ev::hashchange, move |_| {
        store_hash.route.set(hash_route());
    });

    view! {
        <div class="app">
            <Header />
            <main>
                {move || {
                    let route = store.route.get();
                    render_route(&store, &route)
                }}
            </main>
            <Footer />
        </div>
    }
}

fn render_route(_store: &Store, route: &str) -> AnyView {
    if let Some(id) = route.strip_prefix("/lecon/") {
        view! { <LessonPage id=id.to_string() /> }.into_any()
    } else if let Some(id) = route.strip_prefix("/jeu/") {
        view! { <BenchPage id=id.to_string() /> }.into_any()
    } else {
        match route {
            "/cours" => view! { <CoursesPage /> }.into_any(),
            "/lab" => view! { <LabPage /> }.into_any(),
            "/jeu" => view! { <ArcadePage /> }.into_any(),
            "/gpu" => view! { <GpuPage /> }.into_any(),
            "/progres" => view! { <ProgressPage /> }.into_any(),
            "/a-propos" => view! { <AboutPage /> }.into_any(),
            _ => view! { <HomePage /> }.into_any(),
        }
    }
}

#[component]
fn Header() -> impl IntoView {
    let store = expect_context::<Store>();
    let lang = store.lang;
    let route = store.route;
    let go = {
        let store = store.clone();
        move |r: &'static str| store.go(r)
    };
    view! {
        <header class="top">
            <a class="brand" href="#/" on:click={
                let store = store.clone();
                move |ev| { ev.prevent_default(); store.go("/"); }
            }>
                <img src="assets/owl.svg" alt="ITC owl" />
                <div>
                    <strong>"EastSideRepair"</strong>
                    <span>"Interchouette · ITC"</span>
                </div>
            </a>
            <nav class="nav">
                <button class:active=move || route.get() == "/" on:click={let g=go.clone(); move |_| g("/")}>{move || t(lang.get(), "Accueil", "Home")}</button>
                <button class:active=move || route.get().starts_with("/cours") || route.get().starts_with("/lecon") on:click={let g=go.clone(); move |_| g("/cours")}>{move || t(lang.get(), "Cours", "Lessons")}</button>
                <button class:active=move || route.get() == "/lab" on:click={let g=go.clone(); move |_| g("/lab")}>{move || t(lang.get(), "Labo", "Lab")}</button>
                <button class:active=move || route.get().starts_with("/jeu") on:click={let g=go.clone(); move |_| g("/jeu")}>{move || t(lang.get(), "Arcade", "Arcade")}</button>
                <button class:active=move || route.get() == "/gpu" on:click={let g=go.clone(); move |_| g("/gpu")}>{move || t(lang.get(), "Cartes", "Boards")}</button>
                <button class:active=move || route.get() == "/progres" on:click={let g=go.clone(); move |_| g("/progres")}>{move || t(lang.get(), "Progrès", "Progress")}</button>
                <button class:active=move || route.get() == "/a-propos" on:click={let g=go.clone(); move |_| g("/a-propos")}>{move || t(lang.get(), "À propos", "About")}</button>
                <button class="btn gold" on:click=move |_| {
                    let next = lang.get().toggle();
                    lang.set(next);
                    save_lang(next);
                }>{move || lang.get().code().to_uppercase()}</button>
            </nav>
        </header>
    }
}

#[component]
fn Footer() -> impl IntoView {
    let store = expect_context::<Store>();
    view! {
        <footer>
            <span>{move || t(store.lang.get(), "EastSideRepair — apprendre sans respirer de plomb.", "EastSideRepair — learn without breathing lead.")}</span>
            <span>"Interchouette / ITC · branded for Gregory"</span>
        </footer>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    let store = expect_context::<Store>();
    let lang = store.lang;
    let xp = store.progress;
    view! {
        <section class="hero">
            <div class="card">
                <p class="pill">"1980s bench · modern UI"</p>
                <h1>{move || t(lang.get(), "Répare des GPU. Apprends depuis zéro.", "Fix GPUs. Learn from zero.")}</h1>
                <p class="muted">{move || t(lang.get(),
                    "Cours magistraux, TD, QCM de rappel, puis l'arcade : une carte en panne, des outils, un score. Pas d'atelier réel, pas de fumée.",
                    "Lectures, workshops, recall quizzes, then the arcade: a dead board, tools, a score. No real shop, no fumes.")}</p>
                <div class="row">
                    <button class="btn primary" on:click={
                        let store = store.clone();
                        move |_| store.go("/lecon/r01")
                    }>{move || t(lang.get(), "Commencer les bases", "Start the basics")}</button>
                    <button class="btn" on:click={
                        let store = store.clone();
                        move |_| store.go("/lecon/day-01")
                    }>{move || t(lang.get(), "Jour 1 — électricité", "Day 1 — electricity")}</button>
                    <button class="btn gold" on:click={
                        let store = store.clone();
                        move |_| store.go("/jeu")
                    }>{move || t(lang.get(), "Entrer dans l'arcade", "Enter the arcade")}</button>
                </div>
            </div>
            <div class="card">
                <h3>{move || t(lang.get(), "Niveau", "Level")}</h3>
                <p class="score">{move || format!("Lv {}", xp.get().level())}</p>
                <p class="muted">{move || format!("{} XP", xp.get().xp)}</p>
                <div class="progressbar"><span style=move || format!("width:{}%", (xp.get().xp % 200) / 2)></span></div>
                <p class="muted">{move || t(lang.get(), "Cours → TD → application dans le jeu.", "Lessons → workshop → apply in the game.")}</p>
            </div>
        </section>
    }
}

#[component]
fn CoursesPage() -> impl IntoView {
    let store = expect_context::<Store>();
    let lang = store.lang;
    let progress = store.progress;
    let catalog = store.catalog.clone();
    view! {
        <div class="card">
            <h1>{move || t(lang.get(), "Cours", "Lessons")}</h1>
            <p class="muted">{move || t(lang.get(), "Parcours de rattrapage, puis le plan 12 mois. Dès le jour 2, un QCM ouvre la leçon.", "Remedial track, then the 12-month plan. From day 2, a quiz opens the lesson.")}</p>
        </div>
        <h2>{move || t(lang.get(), "Bases de physique-chimie", "Physics-chemistry basics")}</h2>
        <div class="grid">
            {catalog.lessons.iter().filter(|l| l.track == Track::Remedial).cloned().map(|lesson| {
                lesson_card(&store, lesson, progress, lang)
            }).collect_view()}
        </div>
        <h2>{move || t(lang.get(), "Électronique & GPU", "Electronics & GPU")}</h2>
        <div class="grid">
            {catalog.lessons.iter().filter(|l| l.track == Track::Main).cloned().map(|lesson| {
                lesson_card(&store, lesson, progress, lang)
            }).collect_view()}
        </div>
    }
}

fn lesson_card(
    store: &Store,
    lesson: esr_core::Lesson,
    progress: RwSignal<Progress>,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    let id = lesson.id.clone();
    let id_locked = id.clone();
    let id_btn = id.clone();
    let id_done = id.clone();
    let title_fr = lesson.title.fr.clone();
    let title_en = lesson.title.en.clone();
    let summary_fr = lesson.summary.fr.clone();
    let summary_en = lesson.summary.en.clone();
    let stub = lesson.stub;
    let catalog_a = store.catalog.clone();
    let catalog_b = store.catalog.clone();
    let store = store.clone();
    view! {
        <article class="card" class:locked=move || !progress.get().lesson_unlocked(&catalog_a, &id_locked)>
            <span class="pill">{if stub { "stub" } else { "cours" }}</span>
            <h3>{move || if lang.get() == Lang::Fr { title_fr.clone() } else { title_en.clone() }}</h3>
            <p class="muted">{move || if lang.get() == Lang::Fr { summary_fr.clone() } else { summary_en.clone() }}</p>
            <button class="btn primary" disabled=move || !progress.get().lesson_unlocked(&catalog_b, &id_btn) on:click={
                let id = id.clone();
                move |_| store.go(&format!("/lecon/{id}"))
            }>{move || {
                if progress.get().completed_lessons.contains(&id_done) {
                    t(lang.get(), "Revoir", "Review")
                } else {
                    t(lang.get(), "Ouvrir", "Open")
                }
            }}</button>
        </article>
    }
}

#[component]
fn LessonPage(id: String) -> impl IntoView {
    let store = expect_context::<Store>();
    let Some(lesson) = store.catalog.lesson(&id).cloned() else {
        return view! { <p>"Lesson not found"</p> }.into_any();
    };
    let lang = store.lang;
    let qcm_empty = lesson.qcm.is_empty();
    let qcm_done = RwSignal::new(qcm_empty);
    let qcm_answers = RwSignal::new(vec![None; lesson.qcm.len()]);
    let qcm_checked = RwSignal::new(false);
    let ex_ok = RwSignal::new(0u32);
    let tutor = RwSignal::new(String::new());
    let title = lesson.title.clone();
    let summary = lesson.summary.clone();
    let month = lesson.month;
    let day = lesson.day;
    let qcm = lesson.qcm.clone();
    let qcm_view = qcm.clone();
    let sections = lesson.sections.clone();
    let lesson_submit = lesson.clone();
    let lesson_finish = lesson.clone();
    let lesson_tutor = lesson.clone();

    view! {
        <article class="card">
            <p class="pill">{format!("M{month} · J{day}")}</p>
            <h1>{move || title.get(lang.get()).to_string()}</h1>
            <p class="muted">{move || summary.get(lang.get()).to_string()}</p>

            <Show when=move || !qcm_empty && !qcm_done.get()>
                <h2>{move || t(lang.get(), "QCM de rappel", "Recall quiz")}</h2>
                <div class="qcm">
                    {qcm_view.iter().enumerate().map(|(qi, q)| {
                        let prompt = q.prompt.clone();
                        let answer_index = q.answer_index;
                        let choices = q.choices.clone();
                        view! {
                            <div class="card">
                                <strong>{move || prompt.get(lang.get()).to_string()}</strong>
                                {choices.iter().enumerate().map(|(ci, ch)| {
                                    let ch = ch.clone();
                                    view! {
                                        <button class="btn choice" class:good=move || qcm_checked.get() && qcm_answers.get()[qi]==Some(ci) && ci==answer_index
                                            class:bad=move || qcm_checked.get() && qcm_answers.get()[qi]==Some(ci) && ci!=answer_index
                                            on:click=move |_| {
                                                qcm_answers.update(|a| a[qi] = Some(ci));
                                            }>{move || ch.get(lang.get()).to_string()}</button>
                                    }
                                }).collect_view()}
                            </div>
                        }
                    }).collect_view()}
                </div>
                <button class="btn primary" on:click={
                    let qcm = lesson_submit.qcm.clone();
                    move |_| {
                        qcm_checked.set(true);
                        let answers = qcm_answers.get();
                        let (ok, total) = esr_core::lesson::qcm_score(&qcm, &answers);
                        if total == 0 || ok * 2 >= total {
                            qcm_done.set(true);
                        }
                    }
                }>{move || t(lang.get(), "Valider le QCM", "Submit quiz")}</button>
            </Show>

            <Show when=move || qcm_done.get()>
                {sections.iter().map(|section| render_section(section, lang, ex_ok)).collect_view()}
                <div class="row">
                    <button class="btn primary" on:click={
                        let store = store.clone();
                        let lesson = lesson_finish.clone();
                        move |_| {
                            let lesson = lesson.clone();
                            let mut p = store.progress.get();
                            let qcm_score = if lesson.qcm.is_empty() { 100 } else {
                                let (ok, total) = esr_core::lesson::qcm_score(&lesson.qcm, &qcm_answers.get());
                                (ok * 100).checked_div(total).unwrap_or(100) as u32
                            };
                            p.complete_lesson(&store.catalog, &lesson.id, qcm_score, ex_ok.get());
                            save_progress(&p);
                            store.progress.set(p);
                            store.go("/cours");
                        }
                    }>{move || t(lang.get(), "Terminer la leçon", "Finish lesson")}</button>
                    <button class="btn" on:click={
                        let store = store.clone();
                        let title = lesson_tutor.title.fr.clone();
                        move |_| ask_tutor(store.clone(), format!("Explique simplement: {}", title.clone()), tutor)
                    }>{move || t(lang.get(), "Tuteur IA (si activé)", "AI tutor (if enabled)")}</button>
                </div>
                <p class="muted">{move || tutor.get()}</p>
            </Show>
        </article>
    }.into_any()
}

fn render_section(section: &Section, lang: RwSignal<Lang>, ex_ok: RwSignal<u32>) -> AnyView {
    match section {
        Section::Theory { title, body } | Section::Recap { title, body } => {
            let title = title.clone();
            let body = body.clone();
            view! {
                <section>
                    <h2>{move || title.get(lang.get()).to_string()}</h2>
                    <div class="lesson-body">{move || body.get(lang.get()).to_string()}</div>
                </section>
            }
            .into_any()
        }
        Section::Interactive { widget, title } => {
            let title = title.clone();
            let widget = *widget;
            view! {
                <section>
                    <h2>{move || title.get(lang.get()).to_string()}</h2>
                    {match widget {
                        InteractiveWidget::OhmSim => view! { <OhmSim /> }.into_any(),
                        InteractiveWidget::Multimeter => view! { <TrainerMeter /> }.into_any(),
                    }}
                </section>
            }
            .into_any()
        }
        Section::Exercise { title, items } => {
            let title = title.clone();
            view! {
                <section>
                    <h2>{move || title.get(lang.get()).to_string()}</h2>
                    {items.iter().map(|ex| {
                        let prompt = ex.prompt.clone();
                        let explain = ex.explain.clone();
                        let feedback = RwSignal::new(String::new());
                        let input = RwSignal::new(String::new());
                        match &ex.kind {
                            ExerciseKind::Numeric { unit, .. } => {
                                let unit = unit.clone();
                                let ex = ex.clone();
                                view! {
                                    <div class="card">
                                        <p>{move || prompt.get(lang.get()).to_string()}</p>
                                        <div class="row">
                                            <input prop:value=move || input.get() on:input=move |ev| input.set(event_target_value(&ev)) />
                                            <span>{unit.clone()}</span>
                                            <button class="btn" on:click={
                                                let explain = explain.clone();
                                                move |_| {
                                                    let raw = input.get().replace(',', ".");
                                                    if let Ok(v) = raw.parse::<f64>() {
                                                        if ex.check_numeric(v) {
                                                            ex_ok.update(|n| *n += 20);
                                                            feedback.set(format!("OK — {}", explain.get(lang.get())));
                                                        } else {
                                                            feedback.set(format!("… {}", explain.get(lang.get())));
                                                        }
                                                    }
                                                }
                                            }>"OK"</button>
                                        </div>
                                        <p class="muted">{move || feedback.get()}</p>
                                    </div>
                                }.into_any()
                            }
                            ExerciseKind::Choice { choices, .. } => {
                                let ex = ex.clone();
                                let choices = choices.clone();
                                view! {
                                    <div class="card">
                                        <p>{move || prompt.get(lang.get()).to_string()}</p>
                                        {choices.iter().enumerate().map(|(i, ch)| {
                                            let ch = ch.clone();
                                            let ex = ex.clone();
                                            let explain = explain.clone();
                                            view! {
                                                <button class="btn choice" on:click=move |_| {
                                                    if ex.check_choice(i) {
                                                        ex_ok.update(|n| *n += 20);
                                                        feedback.set(format!("OK — {}", explain.get(lang.get())));
                                                    } else {
                                                        feedback.set(format!("… {}", explain.get(lang.get())));
                                                    }
                                                }>{move || ch.get(lang.get()).to_string()}</button>
                                            }
                                        }).collect_view()}
                                        <p class="muted">{move || feedback.get()}</p>
                                    </div>
                                }.into_any()
                            }
                            ExerciseKind::Text { .. } => view! { <p>"…"</p> }.into_any(),
                        }
                    }).collect_view()}
                </section>
            }.into_any()
        }
    }
}

#[component]
fn OhmSim() -> impl IntoView {
    let v = RwSignal::new(12.0f64);
    let r = RwSignal::new(4.0f64);
    view! {
        <div class="lab">
            <div class="card">
                <label>"U / V: " {move || format!("{:.1}", v.get())}</label>
                <input type="range" min="0" max="24" step="0.5" prop:value=move || v.get().to_string()
                    on:input=move |ev| { if let Ok(x) = event_target_value(&ev).parse() { v.set(x); } } />
                <label>"R Ω: " {move || format!("{:.1}", r.get())}</label>
                <input type="range" min="0.2" max="200" step="0.2" prop:value=move || r.get().to_string()
                    on:input=move |ev| { if let Ok(x) = event_target_value(&ev).parse() { r.set(x); } } />
            </div>
            <div class="meter">
                <div>"I = U / R"</div>
                <div class="big">{move || {
                    let c = OhmCircuit::new(v.get(), r.get());
                    format!("{:.3} A", c.current_a())
                }}</div>
                <div>{move || format!("P = {:.2} W", OhmCircuit::new(v.get(), r.get()).power_w())}</div>
                <div>{move || if OhmCircuit::new(v.get(), r.get()).is_short() { "SHORT / COURT" } else { "loop closed" }}</div>
            </div>
        </div>
    }
}

#[component]
fn TrainerMeter() -> impl IntoView {
    let mode = RwSignal::new(MultimeterMode::Resistance);
    let red = RwSignal::new(TrainerPad::ShortPad);
    let black = RwSignal::new(TrainerPad::Gnd);
    view! {
        <div class="lab">
            <div class="card">
                <div class="row">
                    <button class="btn" on:click=move |_| mode.set(MultimeterMode::VoltageDc)>"V"</button>
                    <button class="btn" on:click=move |_| mode.set(MultimeterMode::Resistance)>"Ω"</button>
                    <button class="btn" on:click=move |_| mode.set(MultimeterMode::Diode)>"Diode"</button>
                </div>
                <p>"Rouge / Red"</p>
                <div class="row">
                    <button class="btn" on:click=move |_| red.set(TrainerPad::BatPlus)>"BAT+"</button>
                    <button class="btn" on:click=move |_| red.set(TrainerPad::R1)>"R1"</button>
                    <button class="btn" on:click=move |_| red.set(TrainerPad::ShortPad)>"SHORT"</button>
                    <button class="btn" on:click=move |_| red.set(TrainerPad::DiodeA)>"DIODE"</button>
                </div>
                <p>"Noir / Black = GND"</p>
                <button class="btn" on:click=move |_| black.set(TrainerPad::Gnd)>"GND"</button>
            </div>
            <div class="meter">
                <div class="big">{move || trainer_measure(mode.get(), red.get(), black.get()).display}</div>
            </div>
        </div>
    }
}

#[component]
fn LabPage() -> impl IntoView {
    let store = expect_context::<Store>();
    view! {
        <div class="card">
            <h1>{move || t(store.lang.get(), "Labo virtuel", "Virtual lab")}</h1>
            <p class="muted">{move || t(store.lang.get(), "Simulateur de loi d'Ohm et multimètre d'entraînement.", "Ohm's law simulator and trainer multimeter.")}</p>
        </div>
        <OhmSim />
        <TrainerMeter />
    }
}

#[component]
fn ArcadePage() -> impl IntoView {
    let store = expect_context::<Store>();
    let lang = store.lang;
    let progress = store.progress;
    let catalog = store.catalog.clone();
    view! {
        <div class="card">
            <h1>{move || t(lang.get(), "Arcade réparation", "Repair arcade")}</h1>
            <p class="muted">{move || t(lang.get(), "Cas inspirés d'un établi réel, sans matériel. Débloque en avançant dans les cours.", "Cases inspired by a real bench, no hardware. Unlock as lessons progress.")}</p>
        </div>
        <div class="grid">
            {catalog.cases.clone().into_iter().map(|case| {
                let id = case.id.clone();
                let id_a = id.clone();
                let id_b = id.clone();
                let title = case.title.clone();
                let brief = case.brief.clone();
                let gpu = catalog.gpu(&case.gpu_id).map(|g| g.name.clone()).unwrap_or_default();
                let store = store.clone();
                let catalog_a = catalog.clone();
                let catalog_b = catalog.clone();
                view! {
                    <article class="card" class:locked=move || !progress.get().case_unlocked(&catalog_a, &id_a)>
                        <span class="pill">{gpu.clone()}</span>
                        <h3>{move || title.get(lang.get()).to_string()}</h3>
                        <p class="muted">{move || brief.get(lang.get()).to_string()}</p>
                        <button class="btn primary" disabled=move || !progress.get().case_unlocked(&catalog_b, &id_b)
                            on:click={
                                let id = id.clone();
                                move |_| store.go(&format!("/jeu/{id}"))
                            }>{move || t(lang.get(), "Jouer", "Play")}</button>
                    </article>
                }
            }).collect_view()}
        </div>
    }
}

#[component]
fn BenchPage(id: String) -> impl IntoView {
    let store = expect_context::<Store>();
    let Some(case) = store.catalog.case(&id).cloned() else {
        return view! { <p>"Case not found"</p> }.into_any();
    };
    let lang = store.lang;
    let session = RwSignal::new(GameSession::start(&case));
    let tool = RwSignal::new(Tool::Inspect);
    let side = RwSignal::new(Side::Front);
    let selected = RwSignal::new(String::new());
    let temp = RwSignal::new(340u16);
    let flow = RwSignal::new(40u8);
    let inject = RwSignal::new(1.0f64);
    let limit = RwSignal::new(1.0f64);
    let message = RwSignal::new(case.brief.get(Lang::Fr).to_string());
    let case_title = case.title.clone();
    let case_symptoms = case.symptoms.clone();
    let case_why = case.why.clone();
    let case_practices = case.practices.clone();
    let case_parts = case.parts.clone();
    let reading = RwSignal::new(String::from("—"));
    let tip = RwSignal::new(String::new());

    let apply_now = {
        let case = case.clone();
        move || {
            let mut s = session.get();
            let action = Action {
                tool: tool.get(),
                target: selected.get(),
                temp_c: Some(temp.get()),
                airflow: Some(flow.get()),
                inject_v: Some(inject.get()),
                current_limit_a: Some(limit.get()),
            };
            let result = s.apply(&case, &action);
            message.set(result.message.get(lang.get()).to_string());
            if let Some(r) = result.reading {
                reading.set(r);
            }
            if result.won {
                let mut p = store.progress.get();
                p.complete_case(&store.catalog, &case.id, s.score.max(0) as u32);
                save_progress(&p);
                store.progress.set(p);
            }
            session.set(s);
        }
    };

    view! {
        <div class="bench">
            <div>
                <div class="card">
                    <h1>{move || case_title.get(lang.get()).to_string()}</h1>
                    <p class="muted">{move || case_symptoms.get(lang.get()).to_string()}</p>
                    <div class="row">
                        <button class="btn" class:active=move || side.get()==Side::Front on:click=move |_| side.set(Side::Front)>"Front"</button>
                        <button class="btn" class:active=move || side.get()==Side::Back on:click=move |_| side.set(Side::Back)>"Back"</button>
                    </div>
                </div>
                <div class="board-wrap">
                    <div class="board" class:back=move || side.get()==Side::Back>
                        {case_parts.iter().map(|part| {
                            let pid = part.id.clone();
                            let label = part.label.clone();
                            let failed = part.failed;
                            let pside = part.side;
                            let x = part.x;
                            let y = part.y;
                            view! {
                                <button class="part"
                                    class:sel=move || selected.get()==pid
                                    class:fail=move || failed && !session.get().repaired
                                    class:hot=move || session.get().psu_on && failed && !session.get().repaired
                                    style=format!("left:{x}%;top:{y}%;")
                                    class:offside=move || side.get()!=pside
                                    on:click={
                                        let pid = part.id.clone();
                                        let apply_now = apply_now.clone();
                                        move |_| {
                                            selected.set(pid.clone());
                                            apply_now();
                                        }
                                    }>{label}</button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </div>
            <div>
                <div class="card">
                    <div class="score">{move || format!("{} pts", session.get().score)}</div>
                    <div class="meter"><div class="big">{move || reading.get()}</div></div>
                    <p>{move || message.get()}</p>
                    <div class="tools">
                        {[
                            (Tool::Inspect, "Inspect"),
                            (Tool::Microscope, "Micro"),
                            (Tool::Ohm, "Ω"),
                            (Tool::Diode, "Diode"),
                            (Tool::Voltage, "V"),
                            (Tool::BenchPsu, "PSU"),
                            (Tool::Thermal, "IR"),
                            (Tool::Flux, "Flux"),
                            (Tool::Iron, "Fer"),
                            (Tool::HotAir, "Air"),
                            (Tool::Reflow, "Reflow"),
                            (Tool::Reball, "Reball"),
                            (Tool::Replace, "Replace"),
                            (Tool::BiosFlash, "BIOS"),
                        ].into_iter().map(|(tl, name)| {
                            view! { <button class="btn" class:active=move || tool.get()==tl on:click=move |_| tool.set(tl)>{name}</button> }
                        }).collect_view()}
                    </div>
                    <div class="row">
                        <label>"°C " <input type="number" prop:value=move || temp.get().to_string() on:input=move |ev| { if let Ok(v)=event_target_value(&ev).parse(){temp.set(v);} } /></label>
                        <label>"Air " <input type="number" prop:value=move || flow.get().to_string() on:input=move |ev| { if let Ok(v)=event_target_value(&ev).parse(){flow.set(v);} } /></label>
                    </div>
                    <div class="row">
                        <label>"Inject V " <input type="number" step="0.1" prop:value=move || inject.get().to_string() on:input=move |ev| { if let Ok(v)=event_target_value(&ev).parse(){inject.set(v);} } /></label>
                        <label>"A lim " <input type="number" step="0.1" prop:value=move || limit.get().to_string() on:input=move |ev| { if let Ok(v)=event_target_value(&ev).parse(){limit.set(v);} } /></label>
                    </div>
                    <div class="row">
                        <button class="btn primary" on:click={
                            let apply_now = apply_now.clone();
                            move |_| apply_now()
                        }>{move || t(lang.get(), "Agir", "Act")}</button>
                        <button class="btn gold" on:click={
                            let case = case.clone();
                            move |_| {
                                let mut s = session.get();
                                if let Some(h) = s.use_hint(&case) {
                                    tip.set(h.get(lang.get()).to_string());
                                }
                                session.set(s);
                            }
                        }>{move || t(lang.get(), "Indice", "Hint")}</button>
                        <button class="btn" on:click={
                            let case = case.clone();
                            move |_| session.set(GameSession::start(&case))
                        }>{move || t(lang.get(), "Recommencer", "Restart")}</button>
                    </div>
                    <p class="muted">{move || tip.get()}</p>
                    <Show when=move || session.get().outcome == CaseOutcome::Won>
                        <div class="card">
                            <h3>{move || t(lang.get(), "Pourquoi / comment", "Why / how")}</h3>
                            <p>{
                                let case_why = case_why.clone();
                                move || case_why.get(lang.get()).to_string()
                            }</p>
                            <ul>{case_practices.iter().cloned().map(|p| {
                                view! { <li>{move || p.get(lang.get()).to_string()}</li> }
                            }).collect_view()}</ul>
                        </div>
                    </Show>
                    <Show when=move || session.get().outcome == CaseOutcome::Burned>
                        <p class="muted">{move || t(lang.get(), "Carte cramée. Recommence, température plus douce.", "Board burned. Restart with a gentler temperature.")}</p>
                    </Show>
                    <div class="log">{move || session.get().log.iter().map(|l| l.get(lang.get()).to_string()).collect::<Vec<_>>().join(" · ")}</div>
                </div>
            </div>
        </div>
    }.into_any()
}

#[component]
fn GpuPage() -> impl IntoView {
    let store = expect_context::<Store>();
    let lang = store.lang;
    view! {
        <div class="card">
            <h1>{move || t(lang.get(), "Galerie de cartes", "Board gallery")}</h1>
            <p class="muted">{move || t(lang.get(), "Modèles NVIDIA et AMD, vus comme à l'établi : face avant et arrière dans l'arcade.", "NVIDIA and AMD models, as on the bench: front and back in the arcade.")}</p>
        </div>
        <div class="grid">
            {store.catalog.gpus.iter().map(|g| {
                let notes_fr = g.notes_fr.clone();
                let notes_en = g.notes_en.clone();
                view! {
                    <article class="card gpu-card" style=format!("border-top-color:{}", g.accent)>
                        <span class="pill">{g.vendor.clone()} " · " {g.year}</span>
                        <h3>{g.name.clone()}</h3>
                        <p>{g.memory.clone()} " · " {g.tdp_w} " W"</p>
                        <p class="muted">{move || if lang.get()==Lang::Fr { notes_fr.clone() } else { notes_en.clone() }}</p>
                    </article>
                }
            }).collect_view()}
        </div>
    }
}

#[component]
fn ProgressPage() -> impl IntoView {
    let store = expect_context::<Store>();
    let lang = store.lang;
    let progress = store.progress;
    view! {
        <div class="card">
            <h1>{move || t(lang.get(), "Progression", "Progress")}</h1>
            <p class="score">{move || format!("Lv {} · {} XP", progress.get().level(), progress.get().xp)}</p>
            <p>{move || format!("{} leçons · {} cas", progress.get().completed_lessons.len(), progress.get().completed_cases.len())}</p>
        </div>
        <div class="grid">
            {store.catalog.achievements.iter().map(|a| {
                let id = a.id.clone();
                let title = a.title.clone();
                let desc = a.description.clone();
                view! {
                    <article class="card" class:locked=move || !progress.get().achievements.contains(&id)>
                        <h3>{move || title.get(lang.get()).to_string()}</h3>
                        <p class="muted">{move || desc.get(lang.get()).to_string()}</p>
                    </article>
                }
            }).collect_view()}
        </div>
    }
}

#[component]
fn AboutPage() -> impl IntoView {
    let store = expect_context::<Store>();
    let lang = store.lang;
    let ai = store.ai;
    view! {
        <div class="card">
            <img src="assets/owl.svg" alt="Interchouette" width="72" height="72" />
            <h1>"EastSideRepair"</h1>
            <p>{move || t(lang.get(),
                "Application d'apprentissage : électronique depuis zéro, puis réparation de cartes graphiques. Marque Interchouette (ITC).",
                "Learning app: electronics from zero, then graphics-card repair. Brand Interchouette (ITC).")}</p>
            <p class="muted">"Gregory · FR default · Linux / Windows / macOS · Tauri + Leptos"</p>
            <h3>{move || t(lang.get(), "Tuteur IA optionnel", "Optional AI tutor")}</h3>
            <label>
                <input type="checkbox" prop:checked=move || ai.get().enabled on:change=move |ev| {
                    let mut next = ai.get();
                    next.enabled = event_target_checked(&ev);
                    save_ai(&next);
                    ai.set(next);
                } />
                {move || t(lang.get(), " Activer (désactivé par défaut)", " Enable (off by default)")}
            </label>
            <p>
                <input prop:value=move || ai.get().url on:input=move |ev| {
                    let mut next = ai.get();
                    next.url = event_target_value(&ev);
                    save_ai(&next);
                    ai.set(next);
                } />
            </p>
            <p class="muted">"Ollama: POST /api/generate"</p>
        </div>
    }
}

fn ask_tutor(store: Store, prompt: String, out: RwSignal<String>) {
    let ai = store.ai.get();
    if !ai.enabled {
        out.set(
            t(
                store.lang.get(),
                "Tuteur désactivé. Active-le dans À propos.",
                "Tutor off. Enable it in About.",
            )
            .into(),
        );
        return;
    }
    out.set("…".into());
    spawn_local(async move {
        let url = format!("{}/api/generate", ai.url.trim_end_matches('/'));
        let body = serde_json::json!({
            "model": "llama3.2",
            "prompt": prompt,
            "stream": false
        });
        match gloo_net::http::Request::post(&url).json(&body) {
            Ok(req) => match req.send().await {
                Ok(resp) => match resp.json::<serde_json::Value>().await {
                    Ok(v) => out.set(
                        v.get("response")
                            .and_then(|x| x.as_str())
                            .unwrap_or("ok")
                            .to_string(),
                    ),
                    Err(e) => out.set(e.to_string()),
                },
                Err(e) => out.set(e.to_string()),
            },
            Err(e) => out.set(e.to_string()),
        }
    });
}

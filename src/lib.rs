// SPDX-License-Identifier: GPL-2.0-or-later
//! VetAsistan: native clinical literature research, adapted from the original iOS project.
use day::prelude::*;
use day_piece_settings::prelude::*;
mod research;
use research::{Article, Species};

day::resources!();
day::day_start!(options: res::window_options(), root);
day::routes! {
    pub(crate) enum Section {
        Search => "search",
        Sources => "sources",
        Settings => "settings",
    }
}

pub fn root() -> impl Piece {
    let prefs = Preferences::new()
        .title(res::str::nav_settings())
        .about(About::from_manifest().website("https://appfair.org"))
        .group(general_group(res::locales::ALL))
        .provider(&day_piece_appfair::APP_FAIR)
        .install();
    let section = Signal::new(Section::Search);
    nav(section)
        .title(res::str::app_title())
        .items((
            item(Section::Search, res::str::nav_search())
                .icon(res::vectors::tab_items)
                .page(search_page),
            item(Section::Sources, res::str::nav_sources())
                .icon(res::vectors::tab_welcome)
                .page(sources),
            prefs
                .nav_item(Section::Settings)
                .map(|i| i.icon(res::vectors::tab_settings)),
        ))
        .id(day::id!(nav))
}

// Keep the heading outside the scroll view. UIKit can then lay the two-child
// page inside the actual safe area instead of drawing a scroll-root header
// under the notch/status bar. The body independently scrolls above the tab bar.
fn safe_page(header: impl Piece, body: impl Piece) -> impl Piece {
    column((
        header
            .padding(Insets::horizontal(Space::L.points()))
            .padding(Insets::top(Space::M.points()))
            .grow(Dimension::Width),
        scroll(body).grow(Dimension::Both),
    ))
    .align(HAlign::Leading)
    .spacing(0.0)
    .grow(Dimension::Both)
}

fn search_page() -> impl Piece {
    let species = Signal::new(Species::Cat);
    let question = Signal::new(String::new());
    let keywords = Signal::new(String::new());
    let result = Signal::new(Vec::<Article>::new());
    let status = Signal::new(String::new());
    let busy = Signal::new(false);
    let key = Signal::new(String::new());
    let consent = Signal::new(false);
    let summary = Signal::new(String::new());
    let searched = Signal::new(String::new());
    let options = [
        (Species::Cat, res::str::cat()),
        (Species::Dog, res::str::dog()),
        (Species::Both, res::str::both()),
        (Species::Other, res::str::other()),
    ];
    safe_page(
        label(res::str::welcome())
            .font(Font::Title2)
            .a11y(|a| a.role(Role::Heading(1)))
            .id(day::id!(welcome)),
        column((
            label(res::str::intro()).secondary(),
            label(res::str::privacy_warning()).font(Font::Footnote),
            picker(species, options).segmented().id(day::id!(species)),
            label(res::str::topic()).font(Font::Headline),
            text_field(question)
                .placeholder(res::str::topic_hint())
                .id(day::id!(question)),
            label(res::str::keywords()).font(Font::Headline),
            text_field(keywords)
                .placeholder(res::str::keywords_hint())
                .id(day::id!(keywords)),
            button(res::str::search_button())
                .enabled(move || {
                    !busy.get()
                        && (!question.get().trim().is_empty() || !keywords.get().trim().is_empty())
                })
                .action(move || {
                    let q = question.get_untracked();
                    let raw = keywords.get_untracked();
                    let terms = if raw.trim().is_empty() {
                        research::local_query(&q)
                    } else {
                        raw
                    };
                    if terms.trim().is_empty() {
                        status.set(res::str::english_required().format());
                        return;
                    }
                    keywords.set(terms.clone());
                    result.set(Vec::new());
                    summary.set(String::new());
                    searched.set(q);
                    busy.set(true);
                    status.set(res::str::loading().format());
                    let animal = species.get_untracked();
                    day::task(async move {
                        match research::search(&terms, animal).await {
                            Ok(articles) => {
                                if articles.is_empty() {
                                    status.set(res::str::no_results().format())
                                } else {
                                    status.set(res::str::results_found().format())
                                }
                                result.set(articles);
                            }
                            Err(e) => status.set(e),
                        }
                        busy.set(false);
                    });
                })
                .id(day::id!(search_button)),
            label(move || status.get()).id(day::id!(status)),
            when(
                move || !result.get().is_empty(),
                move || {
                    column((
                        label(res::str::articles())
                            .font(Font::Title2)
                            .a11y(|a| a.role(Role::Heading(2))),
                        each(
                            items(move || result.get(), |a: &Article| a.pmid.clone()),
                            move |slot| {
                                let article = slot.get();
                                let url = article.url();
                                column((
                                    label(article.title).font(Font::Headline),
                                    label(format!(
                                        "{} · {} · PMID {}",
                                        article.year, article.journal, article.pmid
                                    ))
                                    .font(Font::Footnote)
                                    .secondary(),
                                    label(article.abstract_text).font(Font::Body),
                                    button(res::str::open_pubmed()).action(move || open_link(&url)),
                                ))
                                .spacing(Space::S)
                                .padding(Space::M)
                            },
                        ),
                        label(res::str::ai_section()).font(Font::Title2),
                        label(res::str::ai_warning()).font(Font::Footnote),
                        secure_field(key)
                            .placeholder(res::str::key_hint())
                            .id(day::id!(api_key)),
                        labeled(res::str::consent(), toggle(consent)),
                        button(res::str::summarize())
                            .enabled(move || {
                                !busy.get() && consent.get() && !key.get().trim().is_empty()
                            })
                            .action(move || {
                                let question = searched.get_untracked();
                                let articles = result.get_untracked();
                                let secret = key.get_untracked();
                                if !consent.get_untracked() {
                                    return;
                                }
                                summary.set(String::new());
                                busy.set(true);
                                status.set(res::str::loading_ai().format());
                                day::task(async move {
                                    match research::synthesize(&question, &articles, &secret).await
                                    {
                                        Ok(answer) => {
                                            summary.set(answer);
                                            status.set(res::str::ai_complete().format());
                                        }
                                        Err(e) => status.set(e),
                                    }
                                    busy.set(false);
                                });
                            })
                            .id(day::id!(summarize)),
                        button(res::str::clear_key()).action(move || {
                            key.set(String::new());
                            consent.set(false);
                        }),
                        label(move || summary.get()).id(day::id!(summary)),
                    ))
                    .spacing(Space::M)
                },
            ),
            label(res::str::disclaimer())
                .font(Font::Footnote)
                .secondary(),
        ))
        .align(HAlign::Leading)
        .spacing(Space::M)
        .padding(Space::L)
        .grow(Dimension::Width),
    )
}

fn sources() -> impl Piece {
    safe_page(
        label(res::str::nav_sources())
            .font(Font::Title2)
            .a11y(|a| a.role(Role::Heading(1)))
            .id(day::id!(sources_title)),
        column((
            label(res::str::source_intro()),
            button("PubMed").action(|| open_link("https://pubmed.ncbi.nlm.nih.gov/")),
            button("MSD Veterinary Manual").action(|| open_link("https://www.msdvetmanual.com/")),
            button("WSAVA").action(|| open_link("https://wsava.org/global-guidelines/")),
            button("IRIS").action(|| open_link("https://www.iris-kidney.com/guidelines/")),
            button("ACVIM").action(|| open_link("https://www.acvim.org/")),
            button("ISCAID").action(|| open_link("https://www.iscaid.org/")),
            button("AAHA").action(|| open_link("https://www.aaha.org/resources/")),
            button("AAFP / FelineVMA").action(|| open_link("https://catvets.com/")),
            label(res::str::disclaimer())
                .font(Font::Footnote)
                .secondary(),
        ))
        .spacing(Space::M)
        .align(HAlign::Leading)
        .padding(Space::L)
        .grow(Dimension::Width),
    )
}

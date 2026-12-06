use yew::prelude::*;
use wasm_bindgen::prelude::*;
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = window, js_name = startAdvent)]
    fn start_advent();
}
#[function_component(App)]
fn app() -> Html {
    use_effect_with((), |_| { start_advent(); || () });
    html! {
        <main class="shell">
            <header class="top"><a class="brand" href="https://mikegyver-studio.si/christmas-scout/">{"✦  CHRISTMAS SCOUT"}</a><span id="countdown" class="countdown" aria-label="Time until Christmas"></span><a class="radio" href="https://mikegyver-studio.si/christmas-scout/">{"♫  Countdown & Radio ↗"}</a></header>
            <section class="hero" aria-label="Bethlehem beneath the Christmas star"><div class="hero-copy"><p class="eyebrow">{"M I S S I O N   C H R I S T M A S"}</p><h1>{"25 Missions of Light"}</h1><div class="flourish" aria-hidden="true">{"────── ✧ ──────"}</div><p>{"25 days. 25 acts of kindness. One extraordinary gift."}</p></div></section>
            <div class="season-line"><span>{"✧"}</span>{" A journey of hope, wonder & light "}<span>{"✧"}</span></div>
            <div class="layout"><section class="mission" aria-labelledby="mission-title">
                <div class="nav"><button id="prev">{"← Previous"}</button><button id="today">{"Today"}</button><button id="next">{"Next →"}</button></div>
                <p id="mission-date" class="eyebrow"></p><div id="symbol" class="symbol" aria-hidden="true"></div><h2 id="mission-title">{"Loading today's mission…"}</h2><div class="ornament" aria-hidden="true">{"──── ❦ ────"}</div><blockquote><p id="verse"></p><cite id="reference"></cite></blockquote>
                <h3>{"A little light for today"}</h3><p id="inspiration"></p><div class="challenge"><p class="eyebrow">{"✦  A CHRISTMAS SCOUT CHALLENGE"}</p><p id="challenge"></p><button id="complete" disabled=true>{"Mark mission complete"}</button></div><div class="cami" id="cami-panel"><p class="eyebrow">{"🐪  CAMI THE CAMEL"}</p><h3>{"Watch Cami tell today's mission"}</h3><video id="cami-video" controls=true preload="none" poster="./assets/cami/cami-portrait.jpg"></video><p id="cami-note" class="cami-note"></p></div><p id="status" role="status"></p>
            </section><aside><p class="eyebrow">{"THE ROAD TO BETHLEHEM"}</p><h2>{"Advent Calendar"}</h2><p class="muted">{"Open a little window of wonder each day."}</p><div id="calendar" class="calendar"></div><p class="muted">{"✓ Completed · Future missions can be previewed."}</p><section class="progress-panel"><div><strong>{"Your journey of light"}</strong><span id="progress-text"></span></div><progress id="progress" max="25" value="0"></progress></section><div class="ornament" aria-hidden="true">{"──── ✦ ────"}</div><button id="certificate" disabled=true>{"Print family certificate"}</button><p id="certificate-note" class="muted"></p></aside></div>
            <footer><div class="ornament" aria-hidden="true">{"──── ✧ ────"}</div><p class="footer-name">{"Michael Givens"}</p><p class="studio">{"MIKEGYVER STUDIO"}</p><p>{"Christmas Scout Advent Adventure · v1.1.2"}</p></footer>
        </main>
    }
}
fn main() { yew::Renderer::<App>::new().render(); }

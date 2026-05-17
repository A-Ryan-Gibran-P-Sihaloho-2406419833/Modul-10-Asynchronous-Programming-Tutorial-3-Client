use web_sys::HtmlInputElement;
use yew::functional::*;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::Route;
use crate::User;

#[function_component(Login)]
pub fn login() -> Html {
    let username = use_state(|| String::new());
    let user = use_context::<User>().expect("No context found.");

    let oninput = {
        let current_username = username.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            current_username.set(input.value());
        })
    };

    let onclick = {
        let username = username.clone();
        let user = user.clone();
        Callback::from(move |_| {
            *user.username.borrow_mut() = (*username).clone();
        })
    };

    html! {
        <div class="bg-slate-900 flex flex-col w-screen h-screen justify-center items-center">
            <h1 class="text-4xl text-white font-bold mb-2">{"Welcome to RustyChat 💬"}</h1>
            <p class="text-slate-400 mb-8 italic">{"Ngobrol aman, cepat, dan anti-karat!"}</p>

            <form class="m-4 flex shadow-2xl">
                <input {oninput} class="rounded-l-lg p-4 border-t mr-0 border-b border-l text-white bg-slate-800 border-slate-700 focus:outline-none focus:ring-2 focus:ring-yellow-500" placeholder="Ketik namamu bro..."/>
                <Link<Route> to={Route::Chat}>
                    <button {onclick} disabled={username.len() < 2} class="px-8 rounded-r-lg bg-yellow-500 text-slate-900 font-bold p-4 uppercase border-yellow-500 border-t border-b border-r hover:bg-yellow-400 disabled:opacity-50">
                        {"Masuk!"}
                    </button>
                </Link<Route>>
            </form>

            <Link<Route> to={Route::About}>
                 <div class="text-yellow-400 mt-8 cursor-pointer hover:underline flex items-center">
                     {"💡 Kepo sama aplikasi ini? Klik di sini!"}
                 </div>
            </Link<Route>>
        </div>
    }
}
use yew::prelude::*;
use yew_router::prelude::*;
use crate::Route;

#[function_component(About)]
pub fn about() -> Html {
    html! {
        <div class="bg-slate-900 w-screen h-screen flex flex-col justify-center items-center text-white">
            <h1 class="text-5xl font-bold mb-4">{"🦀 Tentang RustyChat"}</h1>
            <p class="text-lg mb-8 text-center max-w-md text-slate-300">
                {"Aplikasi obrolan ini dibangun dengan tetesan keringat, air mata, dan bahasa pemrograman Rust. Mari lestarikan ekosistem ngoding yang aman, super cepat, dan tanpa memory leaks!"}
            </p>
            <div class="flex space-x-4">
                <Link<Route> to={Route::Login}>
                    <button class="bg-yellow-500 text-slate-900 px-6 py-3 rounded-full font-bold hover:bg-yellow-400 transition shadow-lg flex items-center">
                        {"🚀 Kembali ke Halaman Login"}
                    </button>
                </Link<Route>>
            </div>
        </div>
    }
}
use serde::{Deserialize, Serialize};
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_agent::{Bridge, Bridged};

use crate::{services::event_bus::EventBus, services::websocket::WebsocketService, User};

pub enum Msg {
    HandleMsg(String),
    SubmitMessage,
}

#[derive(Deserialize, Debug)]
struct MessageData {
    from: String,
    message: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MsgTypes {
    Users,
    Register,
    Message,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct WebSocketMessage {
    message_type: MsgTypes,
    data_array: Option<Vec<String>>,
    data: Option<String>,
}

#[derive(Clone)]
struct UserProfile {
    name: String,
    avatar: String,
}

pub struct Chat {
    users: Vec<UserProfile>,
    chat_input: NodeRef,
    wss: WebsocketService,
    messages: Vec<MessageData>,
    _producer: Box<dyn Bridge<EventBus>>,
}

impl Component for Chat {
    type Message = Msg;
    type Properties = ();

    fn create(ctx: &Context<Self>) -> Self {
        let (user, _) = ctx
            .link()
            .context::<User>(Callback::noop())
            .expect("context to be set");

        let mut wss = WebsocketService::new();
        let username = user.username.borrow().clone();

        let message = WebSocketMessage {
            message_type: MsgTypes::Register,
            data: Some(username.to_string()),
            data_array: None,
        };

        if let Ok(_) = wss
            .tx
            .try_send(serde_json::to_string(&message).unwrap())
        {
            log::debug!("message sent successfully");
        }

        let cb = ctx.link().callback(Msg::HandleMsg);
        let _producer = EventBus::bridge(cb);

        Self {
            users: vec![],
            messages: vec![],
            chat_input: NodeRef::default(),
            wss,
            _producer,
        }
    }

    fn update(&mut self, _ctx: &Context<Self>, msg: Self::Message) -> bool {
        match msg {
            Msg::HandleMsg(s) => {
                let msg: WebSocketMessage = serde_json::from_str(&s).unwrap();
                match msg.message_type {
                    MsgTypes::Users => {
                        if let Some(users) = msg.data_array {
                            self.users = users
                                .into_iter()
                                .map(|u| UserProfile {
                                    name: u.clone(),
                                    avatar: format!("https://api.dicebear.com/7.x/pixel-art/svg?seed={}", u),
                                })
                                .collect();
                        }
                        true
                    }
                    MsgTypes::Message => {
                        if let Some(data) = msg.data {
                            let msg_data: MessageData = serde_json::from_str(&data).unwrap();
                            self.messages.push(msg_data);
                        }
                        true
                    }
                    _ => false,
                }
            }
            Msg::SubmitMessage => {
                if let Some(input) = self.chat_input.cast::<HtmlInputElement>() {
                    let text = input.value();
                    input.set_value("");
                    let message = WebSocketMessage {
                        message_type: MsgTypes::Message,
                        data: Some(text),
                        data_array: None,
                    };
                    self.wss.tx.clone().try_send(serde_json::to_string(&message).unwrap()).unwrap();
                }
                false
            }
        }
    }

    fn view(&self, ctx: &Context<Self>) -> Html {
        let submit = ctx.link().callback(|_| Msg::SubmitMessage);


        let link = ctx.link().clone();
        let onkeypress = Callback::from(move |e: KeyboardEvent| {
            if e.key() == "Enter" {
                link.send_message(Msg::SubmitMessage);
            }
        });

        html! {

            <div class="flex w-full h-full font-sans text-slate-200 bg-slate-900 overflow-hidden">
                // Sidebar Users
                <div class="flex-none w-64 h-full bg-slate-800 border-r border-slate-700 shadow-xl">
                    <div class="text-xl p-5 font-bold border-b border-slate-700 flex items-center">
                        {"🟢 Online Users"}
                    </div>
                    <div class="overflow-y-auto h-full p-2">
                        {
                            self.users.clone().iter().map(|u| {
                                html!{
                                    <div class="flex items-center m-2 bg-slate-700 rounded-lg p-2 shadow transition hover:bg-slate-600 cursor-pointer">
                                        <img class="w-10 h-10 rounded-full border-2 border-yellow-500" src={u.avatar.clone()} />
                                        <div class="ml-3 font-medium">{u.name.clone()}</div>
                                    </div>
                                }
                            }).collect::<Html>()
                        }
                    </div>
                </div>

                // Area Chat
                <div class="grow h-full flex flex-col bg-slate-900">
                    <div class="w-full h-16 border-b border-slate-700 bg-slate-800 flex items-center px-6 shadow-md shrink-0">
                        <div class="text-xl font-bold">{"# obrolan rahasia negara"}</div>
                    </div>

                    <div class="w-full grow overflow-auto p-4 flex flex-col space-y-4">
                        {
                            self.messages.iter().map(|m| {
                                let user = self.users.iter().find(|u| u.name == m.from);
                                let avatar = if let Some(u) = user { u.avatar.clone() } else { String::from("") };
                                html!{
                                    <div class="flex items-end w-3/4 max-w-2xl bg-slate-800 p-4 rounded-2xl rounded-bl-none shadow-md border border-slate-700">
                                        <img class="w-10 h-10 rounded-full mr-4" src={avatar} />
                                        <div class="flex flex-col">
                                            <div class="text-sm text-yellow-400 font-bold mb-1">{m.from.clone()}</div>
                                            <div class="text-md text-slate-200">
                                                if m.message.ends_with(".gif") {
                                                    <img class="mt-2 rounded-lg max-w-xs" src={m.message.clone()}/>
                                                } else {
                                                    {m.message.clone()}
                                                }
                                            </div>
                                        </div>
                                    </div>
                                }
                            }).collect::<Html>()
                        }
                    </div>


                    <div class="w-full h-20 bg-slate-800 border-t border-slate-700 flex px-6 items-center shrink-0">

                        <input {onkeypress} ref={self.chat_input.clone()} type="text" placeholder="Kirimkan pesan bermakna dengan bahasa yang sopan dan ramah..." class="block w-full py-3 px-5 bg-slate-700 text-white rounded-full outline-none focus:ring-2 focus:ring-yellow-500 placeholder-slate-400" name="message" required=true />
                        <button onclick={submit} class="ml-4 p-3 shadow-lg bg-yellow-500 hover:bg-yellow-400 w-12 h-12 rounded-full flex justify-center items-center transition transform hover:scale-110">
                            <svg fill="#0f172a" viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg" class="w-6 h-6">
                                <path d="M0 0h24v24H0z" fill="none"></path><path d="M2.01 21L23 12 2.01 3 2 10l15 2-15 2z"></path>
                            </svg>
                        </button>
                    </div>
                </div>
            </div>
        }
    }
}
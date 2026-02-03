use web_sys::{HtmlInputElement, Url};
use yew::prelude::*;

#[function_component(VideoPlayer)]
pub fn video_player() -> Html {
    let video_url = use_state(|| None::<String>);
    let file_input_ref = use_node_ref();

    let on_file_change = {
        let video_url = video_url.clone();
        Callback::from(move |e: Event| {
            let input: HtmlInputElement = e.target_unchecked_into();
            if let Some(files) = input.files() {
                if let Some(file) = files.get(0) {
                    if let Some(old_url) = (*video_url).as_ref() {
                        Url::revoke_object_url(old_url)
                            .unwrap_or_else(|_| log::warn!("Failed to revoke video URL"));
                    }
                    match Url::create_object_url_with_blob(&file) {
                        Ok(url) => video_url.set(Some(url)),
                        Err(err) => log::error!("Error creating video object URL: {:?}", err),
                    }
                }
            }
        })
    };

    let trigger_file_input = {
        let file_input_ref = file_input_ref.clone();
        Callback::from(move |_| {
            if let Some(input) = file_input_ref.cast::<HtmlInputElement>() {
                input.click();
            }
        })
    };

    {
        let video_url_handle = video_url.clone();
        use_effect_with(video_url_handle, move |url_state_handle| {
            let url_to_revoke = (**url_state_handle).clone();
            move || {
                if let Some(url) = url_to_revoke {
                    Url::revoke_object_url(&url).unwrap_or_else(|_| {
                        log::warn!("Failed to revoke video URL on unmount/change")
                    });
                }
            }
        });
    }

    html! {
        // Container removed, simplified to max-w wrapper
        <div class="max-w-2xl mx-auto flex flex-col items-center text-center gap-8 py-12">
            <div class="space-y-2">
                <h2 class="text-3xl font-black tracking-tight self-center">{ "Video Player" }</h2>
                <p class="text-sm opacity-40 uppercase font-black tracking-widest">{ "Premium WASM Media" }</p>
            </div>

            <input
                type="file"
                accept="video/*"
                ref={file_input_ref}
                class="hidden"
                onchange={on_file_change}
            />

            <button
                onclick={trigger_file_input}
                class="btn btn-primary btn-wide btn-lg rounded-2xl transition-all duration-300"
            >
                <svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 10l4.553-2.276A1 1 0 0121 8.618v6.764a1 1 0 01-1.447.894L15 14M5 18h8a2 2 0 002-2V8a2 2 0 00-2-2H5a2 2 0 00-2 2v8a2 2 0 002 2z" />
                </svg>
                { "Load Video" }
            </button>

            <div class="w-full relative group">
            {
                if let Some(url) = (*video_url).as_ref() {
                    html! {
                        <div class="relative rounded-2xl overflow-hidden bg-black aspect-video ring-1 ring-white/10">
                            <video
                                controls=true
                                src={url.clone()}
                                class="w-full h-full"
                            >
                                { "Your browser does not support the video tag." }
                            </video>
                        </div>
                    }
                } else {
                    // Removed card style from placeholder too
                    html! {
                        <div class="rounded-2xl py-20 px-4 border-2 border-dashed border-base-300 flex flex-col items-center gap-4 hover:border-primary/50 transition-colors duration-300">
                            <div class="p-4 rounded-full bg-base-300/50 text-base-content/20">
                                <svg xmlns="http://www.w3.org/2000/svg" class="h-12 w-12" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M7 16a4 4 0 01-.88-7.903A5 5 0 1115.9 6L16 6a5 5 0 011 9.9M15 13l-3-3m0 0l-3 3m3-3v12" />
                                </svg>
                            </div>
                            <p class="text-base-content/40 font-medium">{ "Drop your video file or click to browse" }</p>
                        </div>
                    }
                }
            }
            </div>
        </div>
    }
}

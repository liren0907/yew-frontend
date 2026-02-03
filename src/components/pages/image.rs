use web_sys::{HtmlInputElement, Url};
use yew::prelude::*;

#[function_component(ImageLoader)]
pub fn image_loader() -> Html {
    let image_url = use_state(|| None::<String>);
    let file_input_ref = use_node_ref();

    let on_file_change = {
        let image_url = image_url.clone();
        Callback::from(move |e: Event| {
            let input: HtmlInputElement = e.target_unchecked_into();
            if let Some(files) = input.files() {
                if let Some(file) = files.get(0) {
                    if let Some(old_url) = (*image_url).as_ref() {
                        Url::revoke_object_url(old_url)
                            .unwrap_or_else(|_| log::warn!("Failed to revoke image URL"));
                    }
                    match Url::create_object_url_with_blob(&file) {
                        Ok(url) => image_url.set(Some(url)),
                        Err(err) => log::error!("Error creating image object URL: {:?}", err),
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
        let image_url_handle = image_url.clone();
        use_effect_with(image_url_handle, move |url_state_handle| {
            let url_to_revoke = (**url_state_handle).clone();
            move || {
                if let Some(url) = url_to_revoke {
                    Url::revoke_object_url(&url).unwrap_or_else(|_| {
                        log::warn!("Failed to revoke image URL on unmount/change")
                    });
                }
            }
        });
    }

    html! {
        // Container removed, simplified to max-w wrapper
        <div class="max-w-2xl mx-auto flex flex-col items-center text-center gap-8 py-12">
            <div class="space-y-2">
                <h2 class="text-3xl font-black tracking-tight self-center">{ "Image Loader" }</h2>
                <p class="text-sm opacity-40 uppercase font-black tracking-widest">{ "Premium WASM Graphics" }</p>
            </div>

            <input
                type="file"
                accept="image/*"
                ref={file_input_ref}
                class="hidden"
                onchange={on_file_change}
            />

            <button
                onclick={trigger_file_input}
                class="btn btn-secondary btn-wide btn-lg rounded-2xl transition-all duration-300"
            >
                <svg xmlns="http://www.w3.org/2000/svg" class="h-6 w-6" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16l4.586-4.586a2 2 0 012.828 0L16 16m-2-2l1.586-1.586a2 2 0 012.828 0L20 14m-6-6h.01M6 20h12a2 2 0 002-2V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2z" />
                </svg>
                { "Load Image" }
            </button>

            <div class="w-full relative group">
            {
                if let Some(url) = (*image_url).as_ref() {
                    html! {
                        <div class="relative rounded-2xl overflow-hidden bg-base-200 p-2 ring-1 ring-base-content/5">
                            <img
                                src={url.clone()}
                                alt="Loaded image"
                                class="w-full rounded-xl object-contain max-h-[70vh] transition-transform duration-500"
                            />
                        </div>
                    }
                } else {
                    html! {
                        <div class="rounded-2xl py-20 px-4 border-2 border-dashed border-base-300 flex flex-col items-center gap-4 hover:border-secondary/50 transition-colors duration-300">
                            <div class="p-4 rounded-full bg-base-300/50 text-base-content/20">
                                <svg xmlns="http://www.w3.org/2000/svg" class="h-12 w-12" fill="none" viewBox="0 0 24 24" stroke="currentColor">
                                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16l4.586-4.586a2 2 0 012.828 0L16 16m-2-2l1.586-1.586a2 2 0 012.828 0L20 14m-6-6h.01M6 20h12a2 2 0 002-2V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2z" />
                                </svg>
                            </div>
                            <p class="text-base-content/40 font-medium">{ "Drop your image file or click to browse" }</p>
                        </div>
                    }
                }
            }
            </div>
        </div>
    }
}

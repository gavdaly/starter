use leptos::prelude::*;
use leptos_meta::Title;

#[server(SubmitContactForm)]
pub async fn submit_contact_form(
    name: String,
    email: String,
    message: String,
) -> Result<(), ServerFnError> {
    use tracing::info;

    info!("Contact form submitted:");
    info!("Name: {name}");
    info!("Email: {email}");
    info!("Message: {message}");

    Ok(())
}

#[component]
pub fn ContactPage() -> impl IntoView {
    let submit_contact_form_action = ServerAction::<SubmitContactForm>::new();
    let pending = submit_contact_form_action.pending();
    let value = submit_contact_form_action.value();

    view! {
        <Title text="Contact Us" />
        <h1>"Contact Us"</h1>
        <p>"Please fill out the form below to contact us."</p>
        <ActionForm action=submit_contact_form_action>
            <div class="form-group">
                <label for="name">"Name:"</label>
                <input type="text" id="name" name="name" required />
            </div>
            <div class="form-group">
                <label for="email">"Email:"</label>
                <input type="email" id="email" name="email" required />
            </div>
            <div class="form-group">
                <label for="message">"Message:"</label>
                <textarea id="message" name="message" rows="5" required></textarea>
            </div>
            <button type="submit" disabled=pending>
                "Send Message"
            </button>
        </ActionForm>

        {move || {
            value
                .with(|val| {
                    match val {
                        Some(Ok(())) => view! { <p>"Message sent successfully!"</p> }.into_any(),
                        Some(Err(e)) => view! { <p>"Error: " {e.to_string()}</p> }.into_any(),
                        _ => ().into_any(),
                    }
                })
        }}
    }
}

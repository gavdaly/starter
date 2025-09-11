use playwright::Playwright;

#[tokio::test]
async fn homepage_loads() -> anyhow::Result<()> {
    // Launch Playwright (with browser, e.g. chromium)
    let playwright = Playwright::initialize().await?;
    let browser = playwright.chromium().launcher().launch().await?;
    let context = browser.context_builder().build().await?;
    let page = context.new_page().await?;

    // Go to your local dev server
    page.goto_builder("http://localhost:3000").goto().await?;

    // Assert title or other UI elements
    let title = page.title().await?;
    assert!(title.contains("Welcome to Leptos"));

    Ok(())
}

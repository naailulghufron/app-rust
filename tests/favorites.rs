use app::models::Favorite;
use app::testing::user_with_role;
use laravel::testing::prelude::*;

#[laravel::test]
async fn favorites_toggle_and_are_shared_with_pages(app: Application) -> laravel::Result<()> {
    let user = user_with_role("Admin").await?;

    app.post("/favorites")
        .acting_as(&user)
        .form([("url", "/roles/2"), ("title", "Manager role")])
        .await
        .assert_redirect();
    assert_eq!(
        Favorite::query().filter(Favorite::user_id.eq(user.id)).count().await?,
        1
    );

    app.get("/dashboard").acting_as(&user).await.assert_see("Manager role");

    app.post("/favorites")
        .acting_as(&user)
        .form([("url", "/roles/2"), ("title", "Manager role")])
        .await
        .assert_redirect();
    assert_eq!(
        Favorite::query().filter(Favorite::user_id.eq(user.id)).count().await?,
        0
    );

    Ok(())
}

#[laravel::test]
async fn favorites_must_stay_inside_the_app(app: Application) -> laravel::Result<()> {
    let user = user_with_role("Viewer").await?;

    for url in ["https://evil.example", "//evil.example/path", "javascript:alert(1)"] {
        app.post("/favorites")
            .from("/dashboard")
            .acting_as(&user)
            .form([("url", url), ("title", "x")])
            .await
            .assert_redirect_back_with_errors(&["url"]);
    }

    Ok(())
}

#[laravel::test]
async fn favorites_are_private(app: Application) -> laravel::Result<()> {
    let owner = user_with_role("Viewer").await?;
    let other = user_with_role("Viewer").await?;
    app.post("/favorites")
        .acting_as(&owner)
        .form([("url", "/dashboard"), ("title", "Home")])
        .await;
    let favorite = Favorite::first_where(Favorite::user_id.eq(owner.id)).await?.unwrap();

    app.delete(format!("/favorites/{}", favorite.id))
        .acting_as(&other)
        .await
        .assert_not_found();

    Ok(())
}

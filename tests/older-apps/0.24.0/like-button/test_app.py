from spidder.testing import Screen, click, mock_fetch, render, wait

from app import Feed

POSTS = [
    {"id": 1, "author": "Ada Lovelace", "role": "Engineering", "posted": "2h", "text": "Search is live.",
     "likes": 12, "liked": False, "replies": 3},
    {"id": 2, "author": "Grace Hopper", "role": "Platform", "posted": "5h", "text": "Deploys take 40 s now.",
     "likes": 999, "liked": True, "replies": 8},
]


def heart(screen: Screen, author: str):
    """The like button of the post by this author."""
    post = [card for card in screen.find_all(css="article") if author in card.text][0]
    return post.find(css="button[aria-pressed]")


def test_shows_the_posts_with_their_likes():
    mock_fetch("/api/posts", json=POSTS)
    screen = render(Feed())
    assert heart(screen, "Ada Lovelace").text == "Like12"
    assert heart(screen, "Ada Lovelace").attr("aria-pressed") == "false"
    assert heart(screen, "Grace Hopper").attr("aria-pressed") == "true"


def test_a_like_shows_before_the_server_answers():
    mock_fetch("/api/posts", json=POSTS)
    sent = mock_fetch("/api/posts/1/like", method="PUT", json={"liked": True, "likes": 13}, delay=1)
    screen = render(Feed())
    click(heart(screen, "Ada Lovelace"))
    assert heart(screen, "Ada Lovelace").attr("aria-pressed") == "true"
    assert heart(screen, "Ada Lovelace").text == "Like13"
    wait(1)
    assert sent.requests[0].json == {"liked": True}
    assert heart(screen, "Ada Lovelace").text == "Like13"


def test_the_server_count_wins():
    mock_fetch("/api/posts", json=POSTS)
    mock_fetch("/api/posts/1/like", method="PUT", json={"liked": True, "likes": 20})
    screen = render(Feed())
    click(heart(screen, "Ada Lovelace"))
    assert heart(screen, "Ada Lovelace").text == "Like20"


def test_a_failed_like_goes_back_and_says_why():
    mock_fetch("/api/posts", json=POSTS)
    mock_fetch("/api/posts/1/like", method="PUT", status=503, delay=0.5)
    screen = render(Feed())
    click(heart(screen, "Ada Lovelace"))
    assert heart(screen, "Ada Lovelace").text == "Like13"
    wait(0.5)
    assert heart(screen, "Ada Lovelace").attr("aria-pressed") == "false"
    assert heart(screen, "Ada Lovelace").text == "Like12"
    assert screen.find(role="alert").text == "Couldn't save that. Check your connection and try again."


def test_a_deleted_post_says_so():
    mock_fetch("/api/posts", json=POSTS)
    mock_fetch("/api/posts/1/like", method="PUT", status=404, json={"detail": "No such post"})
    screen = render(Feed())
    click(heart(screen, "Ada Lovelace"))
    assert screen.find(role="alert").text == "This post was deleted, so your like wasn't saved."
    assert heart(screen, "Ada Lovelace").text == "Like12"


def test_unliking_counts_down():
    mock_fetch("/api/posts", json=POSTS)
    sent = mock_fetch("/api/posts/2/like", method="PUT", json={"liked": False, "likes": 998}, delay=1)
    screen = render(Feed())
    click(heart(screen, "Grace Hopper"))
    assert heart(screen, "Grace Hopper").attr("aria-pressed") == "false"
    assert heart(screen, "Grace Hopper").text == "Like998"
    wait(1)
    assert sent.requests[0].json == {"liked": False}


def test_big_counts_are_short():
    mock_fetch("/api/posts", json=[{**POSTS[0], "likes": 1000}, {**POSTS[1], "likes": 12480}])
    screen = render(Feed())
    assert heart(screen, "Ada Lovelace").text == "Like1k"
    assert heart(screen, "Grace Hopper").text == "Like12.5k"


def test_a_click_while_it_sends_is_ignored():
    mock_fetch("/api/posts", json=POSTS)
    sent = mock_fetch("/api/posts/1/like", method="PUT", json={"liked": True, "likes": 13}, delay=1)
    screen = render(Feed())
    click(heart(screen, "Ada Lovelace"))
    click(heart(screen, "Ada Lovelace"))
    wait(1)
    assert len(sent.requests) == 1
    assert heart(screen, "Ada Lovelace").attr("aria-pressed") == "true"


def test_a_failed_load_offers_to_try_again():
    mock_fetch("/api/posts", status=500)
    screen = render(Feed())
    assert "Couldn't load the updates" in screen.find(role="alert").text
    mock_fetch("/api/posts", json=POSTS)
    click(screen.find(role="button", name="Try again"))
    assert screen.has(text="Search is live.")

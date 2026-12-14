import re


def preview(title: str) -> dict[str, str]:
    """Return a URL-friendly preview without storing a record."""
    title = title.strip()
    if not 1 <= len(title) <= 120:
        raise ValueError("Provide a title between 1 and 120 characters.")
    slug = re.sub(r"[^a-z0-9]+", "-", title.lower()).strip("-")
    if not slug:
        raise ValueError("Include at least one ASCII letter or digit.")
    return {"title": title, "slug": slug}

"""Writes brand-logos.tsv from the npm package simple-icons.

    npm pack simple-icons@16.41.0 && tar xzf simple-icons-16.41.0.tgz
    python3 brand-logos.py package brand-logos.tsv

A logo is shown as the company's own, so a domain gets one only if the set took
the logo from that domain under the same name, or if it is listed here.
"""

import json
import re
import sys
import urllib.parse

# Domains that senders use and the rule above does not find.
MORE = """
aliexpress:aliexpress.com android:android.com audible:audible.com audible:audible.de
americanexpress:americanexpress.com bookingdotcom:booking.com deezer:deezer.com
deutschebahn:bahn.de deutschebahn:deutschebahn.com dhl:dhl.com dhl:dhl.de
duckduckgo:duckduckgo.com ebay:ebay.de ebay:ebay.co.uk expedia:expedia.com
facebook:facebook.com facebook:facebookmail.com google:google.com google:google.de
hellofresh:hellofresh.com hellofresh:hellofresh.de imgur:imgur.com
instagram:instagram.com paypal:paypal.de reddit:reddit.com reddit:redditmail.com
steam:steampowered.com strava:strava.com tinder:gotinder.com tinder:tinder.com
todoist:todoist.com tripadvisor:tripadvisor.com trello:trello.com
ubereats:ubereats.com whatsapp:whatsapp.com wise:wise.com klarna:klarna.com
klarna:klarna.de netflix:netflix.de spotify:spotify.de zalando:zalando.de
zalando:zalando.com vodafone:vodafone.de o2:o2online.de zoom:zoom.com
"""


def registrable(url):
    parts = (urllib.parse.urlparse(url).hostname or "").lower().split(".")
    if len(parts) < 2:
        return None
    two = len(parts) > 2 and len(parts[-1]) == 2
    count = 3 if two and parts[-2] in ("co", "com", "org", "net", "ac", "gov") else 2
    return ".".join(parts[-count:])


def main(package, out):
    with open(f"{package}/data/simple-icons.json", encoding="utf-8") as file:
        data = json.load(file)
    icons = data if isinstance(data, list) else data["icons"]
    # Some logos have a licence of their own. Those stay out.
    icons = {
        icon["slug"]: icon
        for icon in icons
        if icon.get("license", {}).get("type", "CC0-1.0") == "CC0-1.0"
        # Apple allows nobody to use its signs. apple.com shows its own.
        and not icon["slug"].startswith(("apple", "icloud"))
    }
    domains = {}
    for slug, icon in icons.items():
        domain = registrable(icon["source"])
        if domain is None:
            continue
        label = domain.split(".")[0]
        if slug in (label, label.replace("-", ""), domain.replace(".", "dot")):
            domains[domain] = slug
    for pair in MORE.split():
        slug, domain = pair.split(":")
        if slug in icons:
            domains[domain] = slug
    lines = []
    for slug in sorted(set(domains.values())):
        with open(f"{package}/icons/{slug}.svg", encoding="utf-8") as file:
            path = re.search(r'<path d="([^"]+)"', file.read()).group(1)
        names = " ".join(sorted(d for d, s in domains.items() if s == slug))
        lines.append(f"{names}\t{icons[slug]['hex']}\t{path}\n")
    with open(out, "w", encoding="utf-8", newline="\n") as file:
        file.writelines(lines)


main(sys.argv[1], sys.argv[2])

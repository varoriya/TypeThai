# Third-Party Notices

TypeThai bundles data from third parties. Their licenses and attributions
are listed below.

## English word list (`src/data/en_words.txt`)

- **Source:** [google-10000-english](https://github.com/first20hours/google-10000-english)
  (the ~10,000 most common English words, "no swears" variant), combined with a
  small hand-curated set of common words.
- **What we use:** only the *bare list of words*. We do **not** use the frequency
  data or ranking. A plain list of dictionary words is a collection of facts and
  is not itself copyrightable; the frequency information (which carries the
  Google/LDC usage caveat) is intentionally excluded.
- **Upstream license:** MIT (repository code). The underlying frequency counts
  originate from the Google Web Trillion Word Corpus via the LDC; TypeThai does
  not redistribute those counts.

If you prefer a list with an unambiguous public-domain dedication, you can swap
in [dwyl/english-words](https://github.com/dwyl/english-words) (Unlicense) by
replacing `src/data/en_words.txt` — no code changes are required.

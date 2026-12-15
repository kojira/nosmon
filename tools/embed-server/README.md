# embed-server

Small local service used by `nosmon-bot` to judge chat topics.

- Model: `cl-nagoya/ruri-v3-30m` (Japanese sentence embeddings, CPU is fine).
- Listens on `127.0.0.1` only. Texts are never stored or logged.
- API: `POST /embed` with `{"texts": ["..."]}` returns `{"vectors": [[...], ...]}`
  (L2-normalised).

```sh
python3 -m venv ~/.local/share/nosmon/embed-venv
~/.local/share/nosmon/embed-venv/bin/pip install -r requirements.txt
~/.local/share/nosmon/embed-venv/bin/python server.py --port 8711
```

Set `embed_url = "http://127.0.0.1:8711"` in the bot config. If the service is
down, the bot falls back to the keyword dictionary. Tests use a mock service
and never download the model.

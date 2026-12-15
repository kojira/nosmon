"""nosmon embedding service: POST /embed {"texts": [...]} -> {"vectors": [...]}.

Runs cl-nagoya/ruri-v3-30m with sentence-transformers and listens on
127.0.0.1 only. Texts are embedded in memory and never stored or logged.
"""

import argparse
import json
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

MODEL_NAME = "cl-nagoya/ruri-v3-30m"
MAX_TEXTS = 256
MAX_BODY = 1 << 20


def load_model(name):
    from sentence_transformers import SentenceTransformer

    return SentenceTransformer(name)


def make_handler(model):
    class Handler(BaseHTTPRequestHandler):
        def log_message(self, fmt, *args):  # no request logging (texts are private)
            pass

        def _reply(self, code, obj):
            body = json.dumps(obj).encode()
            self.send_response(code)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def do_POST(self):
            if self.path != "/embed":
                return self._reply(404, {"error": "not found"})
            length = int(self.headers.get("Content-Length", "0"))
            if length <= 0 or length > MAX_BODY:
                return self._reply(413, {"error": "bad length"})
            try:
                texts = json.loads(self.rfile.read(length))["texts"]
                assert isinstance(texts, list) and len(texts) <= MAX_TEXTS
                assert all(isinstance(t, str) for t in texts)
            except Exception:
                return self._reply(400, {"error": "expected {\"texts\": [str]}"})
            vectors = model.encode(texts, normalize_embeddings=True)
            return self._reply(200, {"vectors": [v.tolist() for v in vectors]})

    return Handler


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--port", type=int, default=8711)
    ap.add_argument("--model", default=MODEL_NAME)
    args = ap.parse_args()
    server = ThreadingHTTPServer(("127.0.0.1", args.port), make_handler(load_model(args.model)))
    print(f"embed-server on http://127.0.0.1:{args.port} ({args.model})", flush=True)
    server.serve_forever()


if __name__ == "__main__":
    main()

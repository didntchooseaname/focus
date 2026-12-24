"""provider.py PORT_FILE ASKED_FILE [PORT [MOOD_FILE]]: a provider of models on this machine whose answers are written.

It writes its port in PORT_FILE, and each question it gets on a line of ASKED_FILE. What it answers goes by
the last thing it was told: the word of the user, or the end of a tool. A text gets a vector with a number for
each of a few ideas, by the words that it has of each.

The first word of MOOD_FILE, when it has one, is the fault that a text gets instead of its vector: busy, down, keyless,
poor or unknown. After refuses comes a word: only a lot that has it is refused."""
import http.server, json, sys, time

port_file, asked_file = sys.argv[1:3]
port = int(sys.argv[3]) if len(sys.argv) > 3 else 0
mood_file = sys.argv[4] if len(sys.argv) > 4 else None

FAULTS = {
    "busy": (429, "Too many requests", {"Retry-After": "2"}),
    "down": (503, "Overloaded", {}),
    "keyless": (401, "This key is not known here", {}),
    "poor": (402, "No credit is left", {}),
    "unknown": (404, "This model does not exist", {}),
}


def fault_for(texts):
    try:
        with open(mood_file) as told:
            words = told.read().split()
    except (OSError, TypeError):
        return None
    if words[:1] == ["refuses"]:
        return (400, "The input is not valid", {}) if any(words[1] in text for text in texts) else None
    return FAULTS.get(words[0]) if words else None


def call(tool, **arguments):
    return {"tool_calls": [{"index": 0, "id": "c1", "type": "function", "function": {"name": tool, "arguments": json.dumps(arguments)}}]}


def answer(said):
    last = said[-1]
    text = last["content"] if isinstance(last["content"], str) else json.dumps(last["content"])
    if last["role"] == "tool":
        return [{"content": "C'est fait."}], "stop"
    if "attends" in text:
        time.sleep(2)
    if "crée" in text:
        return [call("create_note", path="Idée.md", content="# Idée\n\nDu modèle.\n")], "tool_calls"
    if "ajoute" in text:
        return [call("append_to_note", path="Accueil.md", content="Du modèle.")], "tool_calls"
    return [{"content": "Le plan est dans "}, {"content": "[[Alpha]].\n\n- un\n- deux\n"}], "stop"


IDEAS = [["chat", "félin", "miaule"], ["moteur", "voiture", "conduire"], ["pain", "farine", "four"]]


def vector(text):
    said = text.lower()
    return [0.05] + [float(sum(said.count(word) for word in idea)) for idea in IDEAS]


class Provider(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *_):
        pass

    def send(self, kind, body, status=200, headers={}):
        self.send_response(status)
        for name, value in headers.items():
            self.send_header(name, value)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        self.send("application/json", b'{"data": [{"id": "m"}, {"id": "n"}]}')

    def do_POST(self):
        asked = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        with open(asked_file, "a") as out:
            told = asked["input"] if "input" in asked else asked["messages"][-1]
            out.write(json.dumps(told, ensure_ascii=False) + "\n")
        if "input" in asked:
            fault = fault_for(asked["input"])
            if fault:
                status, why, headers = fault
                return self.send("application/json", json.dumps({"error": {"message": why}}).encode(), status, headers)
            data = [{"index": i, "embedding": vector(text)} for i, text in enumerate(asked["input"])]
            return self.send("application/json", json.dumps({"data": data}).encode())
        deltas, finish = answer(asked["messages"])
        events = [{"choices": [{"index": 0, "delta": d, "finish_reason": None}]} for d in deltas]
        events.append({"choices": [{"index": 0, "delta": {}, "finish_reason": finish}], "usage": {"prompt_tokens": 5, "completion_tokens": 2}})
        self.send("text/event-stream", b"".join(b"data: " + json.dumps(e).encode() + b"\n\n" for e in events) + b"data: [DONE]\n\n")


server = http.server.ThreadingHTTPServer(("127.0.0.1", port), Provider)
with open(port_file, "w") as out:
    out.write(str(server.server_port))
server.serve_forever()

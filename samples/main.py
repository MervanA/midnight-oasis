"""A python sample exercising class, decorators, and f-strings."""

from __future__ import annotations

import json
import os
from dataclasses import dataclass
from typing import Optional


@dataclass
class Config:
    name: str
    timeout: float = 30.5
    retries: int = 3
    debug: bool = False


def retry(times: int):
    def decorator(fn):
        def wrapper(*args, **kwargs):
            for attempt in range(times):
                try:
                    return fn(*args, **kwargs)
                except (ValueError, KeyError) as exc:
                    if attempt == times - 1:
                        raise
            return None

        return wrapper

    return decorator


class Client:
    def __init__(self, config: Config) -> None:
        self._config = config
        self._base = os.getenv("API_BASE", "https://example.com")

    @retry(times=2)
    def fetch(self, path: str) -> Optional[dict]:
        payload = {"path": path, "timeout": self._config.timeout}
        return json.loads(json.dumps(payload))

    @property
    def label(self) -> str:
        return f"{self._config.name!r} @ {self._base}"


if __name__ == "__main__":
    cfg = Config(name="prod")
    client = Client(cfg)
    result = client.fetch("/health")
    print(client.label, result, 1_000_000)
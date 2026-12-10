"""プロジェクトフォルダーの `声/` を読み、WAV を置く。書きかけの名前に書き終えてから `<台詞の識別子>.wav` へ名前を変え、読む側が書きかけを見ない。
`声/` の直下のファイルだけを見る(下のフォルダーは声のフォルダーの読み方と同じく見ない)。
"""

import os
import re
from dataclasses import dataclass
from enum import Enum
from pathlib import Path

from 声の型 import 台詞の識別子

声のフォルダー名 = "声"
書きかけの拡張子 = ".書きかけ"
台詞の識別子の名前の形 = re.compile(r"[0-9a-f]{16}\.wav")


class 置いた結果(Enum):
    置いた = "置いた"
    既にあった = "既にあった"


@dataclass(frozen=True)
class 声のフォルダー:
    パス: Path

    @classmethod
    def fromプロジェクトフォルダー(cls, プロジェクトフォルダー: Path) -> "声のフォルダー":
        return cls(パス=プロジェクトフォルダー / 声のフォルダー名)

    def iter名前(self) -> tuple[str, ...]:
        """直下のファイルの名前を並べる。フォルダーが無ければ空である。作らない。"""
        if not self.パス.is_dir():
            return ()
        return tuple(sorted(項目.name for 項目 in self.パス.iterdir() if 項目.is_file()))

    def write声(self, 識別子: 台詞の識別子, wavのバイト列: bytes) -> 置いた結果:
        """既にある声は上書きしない。書くのに失敗したら OSError を送出し、書きかけを残さない。"""
        self.パス.mkdir(exist_ok=True)
        書きかけ = self.パス / f"{識別子}.{os.getpid()}{書きかけの拡張子}"
        置き先 = self.パス / f"{識別子}.wav"
        try:
            書きかけ.write_bytes(wavのバイト列)
            return self._名前を変える(書きかけ, 置き先)
        finally:
            書きかけ.unlink(missing_ok=True)

    def _名前を変える(self, 書きかけ: Path, 置き先: Path) -> 置いた結果:
        try:
            os.rename(書きかけ, 置き先)  # Windows の rename は、移す先があると上書きせず失敗する
        except FileExistsError:
            return 置いた結果.既にあった
        return 置いた結果.置いた

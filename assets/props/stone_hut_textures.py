"""石積みの小屋のベースカラーの画像2枚を、決まったバイト列のPNGとして書き出す。

    python stone_hut_textures.py <出力ディレクトリの絶対パス>

Blenderを通さず素のPythonで動かす。Blenderの手続きテクスチャを焼くと画素が実行のたびに揺れうるのに
対し、ここで作った固定のPNGをBlenderへ読ませれば、書き出したglbのバイト列まで決まる。この道は
本体リポジトリの `_doc/設計/Blenderアセット運用.md` 「成果物の扱い」が示している。

書き出すのは石壁と木の屋根の2枚であり、どちらも2048画素四方、実寸で2メートル四方ぶんを覆う。
1メートルあたり1024画素は必要より細かいが、この小屋がテクスチャのブロック圧縮の効きを測る最初の
素材であるため、圧縮する側に余裕を与える密度で作る。

種は固定の定数である。種を引数にすると、同じ名前のファイルが実行ごとに別の模様になりうる。
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import masonry_texture
import plank_texture
import png_write

一辺の画素数 = 2048
石の段の数 = 8
石の段あたりの石の数 = 6
石の種 = 0x5701D3
木の板の数 = 8
木の種 = 0x2E91A7

石の画像の名前 = "stone_hut_stone_basecolor.png"
木の画像の名前 = "stone_hut_wood_basecolor.png"


def 出力ディレクトリを取り出す():
    """第1引数を出力先として読む。引数が無ければ既定値を使わずに落とす。"""
    引数一覧 = sys.argv[1:]
    if len(引数一覧) != 1:
        raise SystemExit(f"出力ディレクトリの絶対パスを1つだけ渡す必要がある(受け取った引数: {引数一覧})")
    if not os.path.isdir(引数一覧[0]):
        raise SystemExit(f"出力ディレクトリが無い: {引数一覧[0]}")
    return 引数一覧[0]


def 画像2枚を書き出す():
    出力ディレクトリ = 出力ディレクトリを取り出す()

    石のパス = os.path.join(出力ディレクトリ, 石の画像の名前)
    石の大きさ = png_write.RGB画像を書き出す(
        石のパス,
        一辺の画素数,
        一辺の画素数,
        masonry_texture.石積みの模様の行を作る(一辺の画素数, 石の段の数, 石の段あたりの石の数, 石の種),
    )
    print(f"[stone_hut_textures] 石壁: {石のパス} ({石の大きさ}バイト)")

    木のパス = os.path.join(出力ディレクトリ, 木の画像の名前)
    木の大きさ = png_write.RGB画像を書き出す(
        木のパス,
        一辺の画素数,
        一辺の画素数,
        plank_texture.板張りの模様の行を作る(一辺の画素数, 木の板の数, 木の種),
    )
    print(f"[stone_hut_textures] 木の屋根: {木のパス} ({木の大きさ}バイト)")


画像2枚を書き出す()

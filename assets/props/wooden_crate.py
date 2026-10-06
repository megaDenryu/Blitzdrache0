"""木箱1体をエンジンのglTF入力契約に合わせてglbへ書き出す来歴スクリプト。

呼び出し形は本体リポジトリの _doc/設計/Blenderアセット運用.md 「Blenderの実行形」に従う。

    blender.exe --background --factory-startup --python wooden_crate.py -- <出力glbの絶対パス>

寸法は実測スケールで、一辺0.8メートルの立方体である。原点は接地面の中央に置く。
床へ置く小物の配置は接地面を基準に決まるため、原点を体積の中心に置くと配置側が毎回高さの半分を補正することになる。

テクスチャは持たず、色はベースカラー係数だけで与える。埋め込みPNGはバイト列が実行ごとに揺れるため、
コミットしたglbの差分が絵の変化と対応しなくなる。

上方向の軸は書き出し器が吸収する。Blenderは+Zが上、glTFは+Yが上であり、export_yup=True は
向きの変換を頂点座標へ焼き込んでノード変換を単位行列のまま残す(5.2.0で実測)。エンジンのローダーは
ノード変換を読まないため、ノードへ回転が残る書き出しは絵が宣言と食い違う。
"""

import struct
import sys

import bmesh
import bpy

一辺メートル = 0.8
枠の幅メートル = 0.07
板のくぼみメートル = 0.015
ベースカラー = (0.42, 0.26, 0.13, 1.0)
金属度 = 0.0
粗さ = 0.72
オブジェクト名 = "SM_Prop_WoodenCrate_08m_01"
マテリアル名 = "M_Prop_WoodenCrate"
面積の下限 = 1.0e-9
期待する頂点数 = 32
期待する面数 = 30


def 出力パスを取り出す():
    """`--` の後の第1引数を出力先として読む。引数が無ければ既定値を使わずに落とす。"""
    if "--" not in sys.argv:
        raise SystemExit("引数の区切り -- が無い。呼び出し形はモジュール冒頭のとおりである")
    引数一覧 = sys.argv[sys.argv.index("--") + 1:]
    if len(引数一覧) != 1:
        raise SystemExit(f"出力glbの絶対パスを1つだけ渡す必要がある(受け取った引数: {引数一覧})")
    return 引数一覧[0]


def 既定のシーンを空にする():
    """--factory-startup でも既定のCubeとカメラとライトが残るため、名前順で全削除する。"""
    for オブジェクト in sorted(bpy.data.objects, key=lambda 対象: 対象.name):
        bpy.data.objects.remove(オブジェクト, do_unlink=True)


def 木箱の形を組む(bm):
    """立方体の6面へ枠を残した窪みを作る。板を落とすことで面ごとの明るさが3段に分かれ、形が絵で読み取れる。"""
    bmesh.ops.create_cube(bm, size=一辺メートル)
    bmesh.ops.translate(bm, verts=bm.verts, vec=(0.0, 0.0, 一辺メートル / 2.0))
    bmesh.ops.inset_individual(
        bm,
        faces=list(bm.faces),
        thickness=枠の幅メートル,
        depth=-板のくぼみメートル,
        use_even_offset=True,
    )
    bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=1.0e-5)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))


def 自己検査する(bm):
    """書き出す前に成果物を測る。破れがあれば書き出さずに落とす。返すのは報告用の文字列である。"""
    bm.verts.ensure_lookup_table()
    bm.edges.ensure_lookup_table()
    bm.faces.ensure_lookup_table()

    非多様体の辺数 = sum(1 for 辺 in bm.edges if not 辺.is_manifold)
    四角形でない面数 = sum(1 for 面 in bm.faces if len(面.verts) != 4)
    面積が零に近い面数 = sum(1 for 面 in bm.faces if 面.calc_area() < 面積の下限)
    符号付き体積 = bm.calc_volume(signed=True)
    最小 = [min(頂点.co[軸] for 頂点 in bm.verts) for 軸 in range(3)]
    最大 = [max(頂点.co[軸] for 頂点 in bm.verts) for 軸 in range(3)]

    破れ一覧 = []
    if 非多様体の辺数 != 0:
        破れ一覧.append(f"非多様体の辺が{非多様体の辺数}本ある")
    if 四角形でない面数 != 0:
        破れ一覧.append(f"四角形でない面が{四角形でない面数}枚ある")
    if 面積が零に近い面数 != 0:
        破れ一覧.append(f"面積が零に近い面が{面積が零に近い面数}枚ある")
    if 符号付き体積 <= 0.0:
        破れ一覧.append(f"符号付き体積が{符号付き体積}で、閉じた形の法線が外を向いていない")
    if len(bm.verts) != 期待する頂点数 or len(bm.faces) != 期待する面数:
        破れ一覧.append(f"頂点{len(bm.verts)}・面{len(bm.faces)}が期待({期待する頂点数}・{期待する面数})と違う")
    if abs(最小[2]) > 1.0e-6:
        破れ一覧.append(f"接地面のZが{最小[2]}で、原点が接地面に無い")
    if 破れ一覧:
        raise SystemExit("形の検査に失敗した: " + " / ".join(破れ一覧))

    return (
        f"頂点{len(bm.verts)}・辺{len(bm.edges)}・面{len(bm.faces)}、"
        f"体積{符号付き体積:.6f}立方メートル、"
        f"境界箱 最小({最小[0]:.3f}, {最小[1]:.3f}, {最小[2]:.3f}) 最大({最大[0]:.3f}, {最大[1]:.3f}, {最大[2]:.3f})"
    )


def マテリアルを作る():
    """1メッシュ1マテリアルの契約に合わせた唯一の材質。裏表を捨てない設定のままにして片面表示を宣言しない。"""
    材質 = bpy.data.materials.new(マテリアル名)
    材質.use_backface_culling = False
    主ノード = 材質.node_tree.nodes["Principled BSDF"]
    主ノード.inputs["Base Color"].default_value = ベースカラー
    主ノード.inputs["Metallic"].default_value = 金属度
    主ノード.inputs["Roughness"].default_value = 粗さ
    return 材質


def オブジェクトを作る():
    """四角形で組んでから検査し、最後に三角形化する。三角形化を書き出し器へ任せると分割の仕方を作者が決められない。"""
    bm = bmesh.new()
    木箱の形を組む(bm)
    報告 = 自己検査する(bm)
    bmesh.ops.triangulate(bm, faces=list(bm.faces))
    メッシュ = bpy.data.meshes.new(オブジェクト名)
    bm.to_mesh(メッシュ)
    bm.free()
    メッシュ.update()
    メッシュ.materials.append(マテリアルを作る())
    オブジェクト = bpy.data.objects.new(オブジェクト名, メッシュ)
    bpy.context.scene.collection.objects.link(オブジェクト)
    print(f"[wooden_crate] 四角形での構成: {報告}")
    print(f"[wooden_crate] 三角形化後: 三角形{len(メッシュ.polygons)}枚")
    return オブジェクト


def 書き出す(出力パス):
    """UVとテクスチャと接線を持たせない。テクスチャが無い契約では、UVも接線もローダー側で充填される。"""
    bpy.ops.export_scene.gltf(
        filepath=出力パス,
        export_format="GLB",
        use_selection=False,
        export_yup=True,
        export_apply=False,
        export_materials="EXPORT",
        export_normals=True,
        export_tangents=False,
        export_texcoords=False,
        export_cameras=False,
        export_lights=False,
        export_animations=False,
        export_skins=False,
        export_morph=False,
        export_extras=False,
        export_attributes=False,
    )


def ノード変換が単位行列かを確かめる(出力パス):
    """書き出したglbのJSONを読み、ノードが変換を持たないことを確かめる。ローダーはノード変換を読まないため、
    ここに回転や平行移動が残ると絵が宣言と食い違う。"""
    with open(出力パス, "rb") as ファイル:
        バイト列 = ファイル.read()
    json長, _ = struct.unpack_from("<II", バイト列, 12)
    import json as json_module

    文書 = json_module.loads(バイト列[20:20 + json長].decode("utf-8"))
    ノード一覧 = 文書.get("nodes", [])
    if len(ノード一覧) != 1:
        raise SystemExit(f"ノードが{len(ノード一覧)}個ある。1メッシュ1ノードでなければローダーが配置を作れない")
    変換の鍵一覧 = [鍵 for 鍵 in ("matrix", "rotation", "translation", "scale") if 鍵 in ノード一覧[0]]
    if 変換の鍵一覧:
        raise SystemExit(f"ノードが変換{変換の鍵一覧}を持つ。ローダーはノード変換を読まないため絵が宣言と食い違う")
    print(f"[wooden_crate] メッシュ{len(文書.get('meshes', []))}個・マテリアル{len(文書.get('materials', []))}個・ノード変換なし")


def 実行する():
    出力パス = 出力パスを取り出す()
    既定のシーンを空にする()
    オブジェクトを作る()
    書き出す(出力パス)
    ノード変換が単位行列かを確かめる(出力パス)
    print(f"[wooden_crate] 書き出した: {出力パス}")


実行する()

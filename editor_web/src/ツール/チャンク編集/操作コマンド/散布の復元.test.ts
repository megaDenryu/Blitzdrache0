import { it } from 'node:test'
import assert from 'node:assert/strict'
import { 初期ワールド状態を生成する } from '../編集モデル/index.ts'
import { apply編集コマンド, apply差し戻し } from './index.ts'

it('散布設定の変更を取り消すと安定識別子と位置がすべて元へ戻る', () => {
    const チャンク座標 = { x: 1, z: 0 }
    const 状態 = 初期ワールド状態を生成する(チャンク座標)
    const チャンク = 状態.チャンクを取得する(チャンク座標)
    const 元の個体一覧 = チャンク.calc散布の個体一覧()
    const 差し戻し = apply編集コマンド(状態, {
        種類: '散布設定を変更する',
        値: { チャンク座標, 新しい設定: { 最小間隔メートル: 8, 乱数の種: 4321n } },
    })
    assert.notDeepStrictEqual(チャンク.calc散布の個体一覧(), 元の個体一覧)
    apply差し戻し(状態, 差し戻し)
    assert.deepStrictEqual(チャンク.calc散布の個体一覧(), 元の個体一覧)
})

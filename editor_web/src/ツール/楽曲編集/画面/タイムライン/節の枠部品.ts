import { div, span, DivC, LV2HtmlComponentBase, 配線ポート } from 'sengen-ui'
import type { I配線可能 } from 'sengen-ui'
import type { 曲の節 } from '../../../../生成/編集資源契約.ts'
import { 節の繰り返し回数選択欄 } from '../パネル/共通/節の繰り返し回数選択欄.ts'
import type { カード位置 } from '../../編集モデル/index.ts'
import type { カード部品 } from './カード部品.ts'
import { 節の操作ボタン群 } from './節の操作ボタン群.ts'
import type { 節の操作の押せるか } from './節の操作の押せるかを計算する.ts'
import type { 節の操作Kind } from './節の操作の種類.ts'
import { 節の枠, 節の枠見出し, 節の枠見出し文言, 節の枠見出し操作, 節の枠カード列 } from './スタイル.css.ts'

export interface I節の枠配線 {
    readonly on操作: (種類: 節の操作Kind) => void
    readonly on繰り返し回数変更: (新しい繰り返し回数: number) => void
}

// 同じ節に属するカードを括る枠。見出しにパターンの表示名と繰り返し回数選択欄を出し、
// 削除・複製・前後挿入・前後移動の6つの操作をすべてここへ集める(カードは選択だけを受け持つ、issue #87)。
// 繰り返し回数選択欄は曲構成パネルの節の詳細と同じ部品を使い回す(issue #92)。
// 保持する情報は先頭カードの位置と見出しの文言だけに閉じ、中身のカードの列は外から受け取る
// (節の枠部品は、issue #87でパターンの枠が後で育つことを前提にして、いま持つ情報を最小に保つ)。
export class 節の枠部品 extends LV2HtmlComponentBase implements I配線可能<I節の枠配線> {
    protected _componentRoot: DivC
    public readonly 先頭カードの位置: カード位置
    private readonly _配線: 配線ポート<I節の枠配線> = new 配線ポート<I節の枠配線>('節の枠部品')
    private readonly _操作ボタン群: 節の操作ボタン群
    private readonly _回数選択: 節の繰り返し回数選択欄

    public constructor(
        先頭カードの位置: カード位置,
        見出しの文言: string,
        節: 曲の節,
        カード部品列: readonly カード部品[],
        押せるか: 節の操作の押せるか,
    ) {
        super()
        this.先頭カードの位置 = 先頭カードの位置
        this._操作ボタン群 = new 節の操作ボタン群(押せるか)
        this._回数選択 = new 節の繰り返し回数選択欄(節)
        const 見出し = div({ class: 節の枠見出し }).childs([
            span({ class: 節の枠見出し文言, text: `${見出しの文言} ×` }),
            this._回数選択,
            div({ class: 節の枠見出し操作 }).childs([this._操作ボタン群]),
        ])
        this._componentRoot = div({ class: 節の枠 }).childs([
            見出し,
            div({ class: 節の枠カード列 }).childs([...カード部品列]),
        ])
    }

    public 配線する(配線: I節の枠配線): this {
        this._配線.配線する(配線)
        this._操作ボタン群.配線する({
            on操作: (種類) => {
                if (this._配線.配線済みか) this._配線.先.on操作(種類)
            },
        })
        this._回数選択.onSelectChange(() => {
            if (this._配線.配線済みか) this._配線.先.on繰り返し回数変更(this._回数選択.選ばれた繰り返し回数())
        })
        return this
    }

    public override delete(): void {
        this._操作ボタン群.delete()
        this._回数選択.delete()
        super.delete()
    }
}

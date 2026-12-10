import { div, LV2HtmlComponentBase, span, 配線ポート, type DivC, type I配線可能 } from 'sengen-ui'
import type { ファイルの行の内容 } from '../../モデル/プロジェクトの木/行の内容.ts'
import { 行の内容が同じか } from '../../モデル/プロジェクトの木/行の内容が同じか.ts'
import type { 木の位置 } from '../../モデル/プロジェクトの木/木の位置.ts'
import { 行のボタン } from './行のボタン.ts'
import { 行の札 } from './行の札.ts'
import { 理由の欄 } from './理由の欄.ts'
import { 行の外枠のクラス, 種類の見出しのクラス, 自動保存の文のクラス, 名前のクラス } from './style.css.ts'

export interface Iファイルの行配線 {
    on押した(行: ファイルの行の内容): void
}

// ファイルの行とは、エクスプローラーのファイル1つの行のことである。名前の横に、種類の見出しと自動保存の文を文字で出す。
// 道具で開ける行を押すと開く。開けない行を押すと選ぶだけで、選んでいる間、行の下に開けない理由を1行出す。
// 行の部品は位置ごとに1つ作り、内容が変わったときは更新する(作り直さない)。キーボードのフォーカスが、押した後も同じ行に残るためである。
export class ファイルの行 extends LV2HtmlComponentBase implements I配線可能<Iファイルの行配線> {
    readonly 行の種類 = 'ファイル'
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<Iファイルの行配線>('ファイルの行')
    private readonly _ボタン = new 行のボタン()
    private readonly _種類の札 = new 行の札(種類の見出しのクラス)
    private readonly _自動保存の札 = new 行の札(自動保存の文のクラス)
    private readonly _理由 = new 理由の欄()
    private 今の行: ファイルの行の内容

    constructor(行: ファイルの行の内容) {
        super()
        this.今の行 = 行
        this._componentRoot = this._ルートを構築する(行)
        this.反映する(行)
    }

    配線する(配線: Iファイルの行配線): this {
        this._配線.配線する(配線)
        return this
    }

    位置(): 木の位置 {
        return this.今の行.位置
    }

    更新する(行: ファイルの行の内容): this {
        if (行の内容が同じか(this.今の行, 行)) return this
        this.今の行 = 行
        this.反映する(行)
        return this
    }

    private _ルートを構築する(行: ファイルの行の内容): DivC {
        return (
            div({ class: 行の外枠のクラス }).childs([
                this._ボタン.childs([span({ text: 行.位置.名前(), class: 名前のクラス }), this._種類の札, this._自動保存の札]).onClick(() => this._配線.先.on押した(this.今の行)),
                this._理由])
        )
    }

    private 反映する(行: ファイルの行の内容): void {
        this._ボタン.見た目を置く(行.深さ, 行.選ばれているか)
        this._種類の札.文を置く(行.種類の見出し)
        this._自動保存の札.文を置く(行.自動保存の文)
        this._理由.理由を置く(行.見せる理由, 行.深さ)
    }
}

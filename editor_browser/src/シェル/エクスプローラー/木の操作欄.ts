import { div, LV2HtmlComponentBase, textInput, 配線ポート, type DivC, type I配線可能 } from 'sengen-ui'
import type { 取り直しの進み } from '../モデル/取り直しの進み.ts'
import type { 種類の絞り込みの候補 } from '../モデル/プロジェクトの木/種類の絞り込みの候補.ts'
import { 入力欄のクラス, 押せるボタン } from '../道具のページの契約/index.ts'
import { 絞り込みの行のクラス, 絞り込み入力のクラス, 操作欄のクラス } from './style.css.ts'
import { 種類の絞り込み選択 } from './種類の絞り込み選択.ts'

export interface I木の操作欄配線 {
    on取り直す(): void
    on名前で絞り込む(文字: string): void
    on種類で絞り込む(見出し: string | null): void
}

// 木の操作欄とは、木の上に置く、名前の絞り込みの入力・種類の絞り込みの選択・取り直すボタンのことである。エディターにつながっていないときと、取り直している間は、取り直すボタンを押せない。
export class 木の操作欄 extends LV2HtmlComponentBase implements I配線可能<I木の操作欄配線> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<I木の操作欄配線>('木の操作欄')
    private readonly _取り直す = new 押せるボタン('取り直す')
    private readonly _種類の選択 = new 種類の絞り込み選択()

    constructor() {
        super()
        const 名前の入力 = textInput({ placeholder: '名前で絞り込む', class: [入力欄のクラス, 絞り込み入力のクラス] })
        名前の入力.onInput(() => this._配線.先.on名前で絞り込む(名前の入力.getValue()))
        this._種類の選択.onChange(() => this._配線.先.on種類で絞り込む(this._種類の選択.選んでいる見出し()))
        this._componentRoot = (
            div({ class: 操作欄のクラス }).childs([
                div({ class: 絞り込みの行のクラス }).childs([名前の入力, this._取り直す.onClick(() => this._配線.先.on取り直す())]),
                this._種類の選択])
        )
    }

    配線する(配線: I木の操作欄配線): this {
        this._配線.配線する(配線)
        return this
    }

    // 取り直している間は、押せなくして、ボタンの文字でそのことを見せる。終わったことは、お知らせ欄に出る。
    取り直しを置く(つながっているか: boolean, 進み: 取り直しの進み): void {
        const 取り直している = 進み === '取り直している'
        const 文 = 取り直している ? '取り直している' : '取り直す'
        if (this._取り直す.getTextContent() !== 文) this._取り直す.setTextContent(文)
        this._取り直す.使えるかを設定する(つながっているか && !取り直している)
    }

    種類の候補を置く(候補: 種類の絞り込みの候補): void {
        this._種類の選択.候補を映す(候補)
    }
}

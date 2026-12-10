import { button, div, LV2HtmlComponentBase, span, 配線ポート, type DivC, type I配線可能 } from 'sengen-ui'
import type { ファイルの行の内容 } from '../../モデル/プロジェクトの木/行の内容.ts'
import { 深さの変数, 理由のクラス, 種類の見出しのクラス, 自動保存の文のクラス, 行のボタンのクラス, 行の外枠のクラス, 選択の状態, 名前のクラス } from './style.css.ts'

export interface Iファイルの行配線 {
    on押した(): void
}

// ファイルの行とは、木のファイル1つの行のことである。名前の横に、種類の見出しと自動保存の文を文字で出す。
// 道具で開ける行を押すと開く。開けない行を押すと選ぶだけで、選んでいる間、行の下に開けない理由を1行出す。
export class ファイルの行 extends LV2HtmlComponentBase implements I配線可能<Iファイルの行配線> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<Iファイルの行配線>('ファイルの行')

    constructor(行: ファイルの行の内容) {
        super()
        this._componentRoot = (
            div({ class: 行の外枠のクラス }).childs([
                button({ class: 行のボタンのクラス })
                    .childs([
                        span({ text: 行.名前, class: 名前のクラス }),
                        span({ text: 行.種類の見出し, class: 種類の見出しのクラス }),
                        行.自動保存の文 === null ? undefined : span({ text: 行.自動保存の文, class: 自動保存の文のクラス })])
                    .setCssVariable(深さの変数, String(行.深さ))
                    .toggleAttribute(選択の状態.attribute, 行.選ばれているか, 選択の状態.value.選択中)
                    .onClick(() => this._配線.先.on押した()),
                行.選ばれているか && 行.開き方.種類 === '開けない' ? div({ text: 行.開き方.理由, class: 理由のクラス }).setCssVariable(深さの変数, String(行.深さ)) : undefined])
        )
    }

    配線する(配線: Iファイルの行配線): this {
        this._配線.配線する(配線)
        return this
    }
}

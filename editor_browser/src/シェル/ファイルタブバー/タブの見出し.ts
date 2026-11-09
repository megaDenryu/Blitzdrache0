import { button, div, LV2HtmlComponentBase, 配線ポート, type DivC, type I配線可能 } from 'sengen-ui'
import { 表示の名前, type ファイルタブの表示 } from '../モデル/ファイルタブの表示.ts'
import { タブの閉じるのクラス, タブの名前のクラス, タブの見出しのクラス, 選択の状態 } from './style.css.ts'

export interface Iタブの見出し配線 {
    on選ぶ(): void
    on閉じる(): void
}

// タブの見出しとは、ファイルタブ1つの名前と閉じるボタンを並べた、ファイルタブバーの1項目のことである。選んでいるタブは枠の色で示す。
export class タブの見出し extends LV2HtmlComponentBase implements I配線可能<Iタブの見出し配線> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<Iタブの見出し配線>('タブの見出し')

    constructor(表示: ファイルタブの表示) {
        super()
        this._componentRoot = (
            div({ class: タブの見出しのクラス }).childs([
                button({ text: 表示の名前(表示), class: タブの名前のクラス }).onClick(() => this._配線.先.on選ぶ()),
                button({ text: '×', class: タブの閉じるのクラス }).setTooltip('閉じる').onClick(() => this._配線.先.on閉じる())])
        )
        this._componentRoot.toggleAttribute(選択の状態.attribute, 表示.選ばれているか, 選択の状態.value.選択中)
    }

    配線する(配線: Iタブの見出し配線): this {
        this._配線.配線する(配線)
        return this
    }
}

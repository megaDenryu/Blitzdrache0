import { button, div, LV2HtmlComponentBase, 配線ポート, type DivC, type I配線可能 } from 'sengen-ui'
import type { プロジェクトフォルダーからの相対パスの表記, 道具の保存先List } from '../../生成/Webの契約.ts'
import { ボタンのクラス } from '../道具のページの契約/index.ts'
import { 案内のクラス, 小見出しのクラス, 道具の節のクラス, 保存先のボタンのクラス } from './style.css.ts'

export interface I道具の節配線 {
    on開く(保存先: プロジェクトフォルダーからの相対パスの表記): void
}

// 道具の節とは、1つの道具の保存先を並べた、エクスプローラーの区切りのことである。ページの無い道具も保存先を出し、見出しで示す。
export class 道具の節 extends LV2HtmlComponentBase implements I配線可能<I道具の節配線> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<I道具の節配線>('道具の節')

    constructor(道具: 道具の保存先List, ページがあるか: boolean) {
        super()
        const 見出し = ページがあるか ? 道具.道具の種類 : `${道具.道具の種類}(ページ無し)`
        const 保存先の表示 =
            道具.保存先list.length === 0
                ? [div({ class: 案内のクラス, text: 'まだ保存先が無い' })]
                : 道具.保存先list.map((保存先) => button({ text: 保存先, class: [ボタンのクラス, 保存先のボタンのクラス] }).onClick(() => this._配線.先.on開く(保存先)))
        this._componentRoot = div({ class: 道具の節のクラス }).childs([div({ class: 小見出しのクラス, text: 見出し }), ...保存先の表示])
    }

    配線する(配線: I道具の節配線): this {
        this._配線.配線する(配線)
        return this
    }
}

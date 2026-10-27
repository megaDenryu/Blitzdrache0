import { div, LV2HtmlComponentBase, textInput, 配線ポート, type DivC, type I配線可能, type TextInputC } from 'sengen-ui'
import type { 拡張子の表記, 置き場からの相対パスの表記, 道具の種類の名前 } from '../../生成/Webの契約.ts'
import { 入力欄のクラス, 押せるボタン } from '../道具のページの契約/index.ts'
import { 道具の選択, type 新しく作れる道具 } from './道具の選択.ts'
import { フォームのクラス, 小見出しのクラス } from './style.css.ts'

export interface I新しく作るフォーム配線 {
    on作る(道具: 道具の種類の名前, 保存先: 置き場からの相対パスの表記): void
}

function 保存先の表記(名前: string, 拡張子: 拡張子の表記): 置き場からの相対パスの表記 {
    return 名前.endsWith(`.${拡張子}`) ? 名前 : `${名前}.${拡張子}`
}

// 新しく作るフォームとは、道具を選び、名前を打って、新しい編集ファイルを作る入力のことである。名前の打ちかけは、画面の幅の区分が変わっても残る(同じ部品を差し替えず移すため)。
export class 新しく作るフォーム extends LV2HtmlComponentBase implements I配線可能<I新しく作るフォーム配線> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<I新しく作るフォーム配線>('新しく作るフォーム')
    private readonly _道具の選択 = new 道具の選択()

    constructor() {
        super()
        const 名前の入力 = textInput({ placeholder: '新しい名前', class: 入力欄のクラス })
        this._componentRoot = (
            div({ class: フォームのクラス }).childs([
                div({ class: 小見出しのクラス, text: '新しく作る' }),
                this._道具の選択,
                名前の入力,
                new 押せるボタン('作る').onClick(() => this.作る(名前の入力))])
        )
    }

    配線する(配線: I新しく作るフォーム配線): this {
        this._配線.配線する(配線)
        return this
    }

    道具を映す(候補List: readonly 新しく作れる道具[]): void {
        this._道具の選択.候補を映す(候補List)
    }

    private 作る(名前の入力: TextInputC): void {
        const 名前 = 名前の入力.getValue().trim()
        const 道具 = this._道具の選択.選んでいる道具()
        if (名前 === '' || 道具 === null) return
        名前の入力.setValue('')
        this._配線.先.on作る(道具.道具の種類, 保存先の表記(名前, 道具.拡張子))
    }
}

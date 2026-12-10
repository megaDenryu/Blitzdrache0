import { div, LV2HtmlComponentBase, textInput, 配線ポート, type DivC, type I配線可能, type TextInputC } from 'sengen-ui'
import type { プロジェクトフォルダーからの相対パスの表記, 道具の種類の名前 } from '../../生成/Webの契約.ts'
import { 場所の下の位置の表記 } from '../モデル/プロジェクトの木/位置の表記.ts'
import { 入力欄のクラス, 押せるボタン } from '../道具のページの契約/index.ts'
import { 道具の選択, type 新しく作れる道具 } from './道具の選択.ts'
import { フォームのクラス, 小見出しのクラス } from './style.css.ts'
import { 保存先の表記 } from './保存先の表記.ts'
import { 場所の表示 } from './場所の表示.ts'

export interface I新しく作るフォーム配線 {
    on作る(道具: 道具の種類の名前, 保存先: プロジェクトフォルダーからの相対パスの表記): void
}

// 新しく作るフォームとは、木で選んでいる場所の下へ、道具を選び、名前を打って、新しい編集ファイルを作る入力のことである。名前の打ちかけは、画面の幅の区分が変わっても残る(同じ部品を差し替えず移すため)。
// 名前に斜線を含めると、場所の下のフォルダーへ作る。
export class 新しく作るフォーム extends LV2HtmlComponentBase implements I配線可能<I新しく作るフォーム配線> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<I新しく作るフォーム配線>('新しく作るフォーム')
    private readonly _道具の選択 = new 道具の選択()
    private readonly _場所 = new 場所の表示()
    private 場所の今: プロジェクトフォルダーからの相対パスの表記 | null = null

    constructor() {
        super()
        const 名前の入力 = textInput({ placeholder: '新しい名前', class: 入力欄のクラス })
        this._componentRoot = (
            div({ class: フォームのクラス }).childs([
                div({ class: 小見出しのクラス, text: '新しく作る' }),
                this._場所,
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

    場所を置く(場所: プロジェクトフォルダーからの相対パスの表記 | null): void {
        this.場所の今 = 場所
        this._場所.場所を置く(場所)
    }

    private 作る(名前の入力: TextInputC): void {
        const 名前 = 名前の入力.getValue().trim()
        const 道具 = this._道具の選択.選んでいる道具()
        if (名前 === '' || 道具 === null) return
        this._配線.先.on作る(道具.道具の種類, 保存先の表記(場所の下の位置の表記(this.場所の今, 名前), 道具.拡張子))
    }
}

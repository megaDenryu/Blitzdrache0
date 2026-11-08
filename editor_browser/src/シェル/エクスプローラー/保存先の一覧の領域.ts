import { div, LV2HtmlComponentBase, 配線ポート, type DivC, type I配線可能 } from 'sengen-ui'
import type { プロジェクトフォルダーからの相対パスの表記, 道具の種類の名前 } from '../../生成/Webの契約.ts'
import type { 保存先の一覧の状態 } from '../モデル/保存先の一覧の状態.ts'
import type { 道具のページの登録簿 } from '../登録簿/道具のページの登録簿.ts'
import { 道具の節 } from './道具の節.ts'
import { 案内のクラス, 領域のクラス } from './style.css.ts'

export interface I保存先の一覧の領域配線 {
    on開く(道具: 道具の種類の名前, 保存先: プロジェクトフォルダーからの相対パスの表記): void
}

// 保存先の一覧の領域とは、エクスプローラーのうち、道具ごとの保存先を並べる所のことである。取得中・プロジェクトフォルダーが決まっていない・取得に失敗した、のときは案内の文を出す。
export class 保存先の一覧の領域 extends LV2HtmlComponentBase implements I配線可能<I保存先の一覧の領域配線> {
    protected _componentRoot: DivC
    private readonly _配線 = new 配線ポート<I保存先の一覧の領域配線>('保存先の一覧の領域')

    constructor() {
        super()
        this._componentRoot = div({ class: 領域のクラス })
    }

    配線する(配線: I保存先の一覧の領域配線): this {
        this._配線.配線する(配線)
        return this
    }

    映す(一覧: 保存先の一覧の状態, 登録簿: 道具のページの登録簿): void {
        switch (一覧.種類) {
            case '取得中':
                this.案内を映す('保存先の一覧を取得している')
                break
            case 'プロジェクトフォルダーが決まっていない':
                this.案内を映す('プロジェクトフォルダーが決まっていない。エディターでプロジェクトフォルダーを選ぶと、保存先が出る')
                break
            case '取得に失敗した':
                this.案内を映す(一覧.理由)
                break
            case '一覧':
                this._componentRoot.clearChildren().childs([
                    ...一覧.道具ごと.map((道具) =>
                        new 道具の節(道具, 登録簿.登録されているか(道具.道具の種類)).配線する({
                            on開く: (保存先) => this._配線.先.on開く(道具.道具の種類, 保存先),
                        })),
                    一覧.読めずに飛ばした項目の数 > 0 ? div({ class: 案内のクラス, text: `読めずに飛ばした項目が ${一覧.読めずに飛ばした項目の数} 件ある` }) : undefined])
                break
        }
    }

    private 案内を映す(文: string): void {
        this._componentRoot.clearChildren().child(div({ class: 案内のクラス, text: 文 }))
    }
}

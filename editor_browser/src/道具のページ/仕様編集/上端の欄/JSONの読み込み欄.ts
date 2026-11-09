import { DivC, fileInput, SpanC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 仕様編集の操作係 } from '../操作/仕様編集の操作係.ts'
import { 本文が大きすぎる理由 } from '../ページの状態/index.ts'
import { ファイルを素データにする } from '../編集モデル/素データ変換.ts'
import { JSONを読み込む } from '../編集モデル/読み込みの検査/JSONの読み込み.ts'
import { ファイル入力のクラス, 結果の印, 結果の文のクラス, 上端の欄のクラス } from './style.css.ts'

// JSONの読み込み欄とは、選んだ JSON のファイルを仕様データとして読み込み、ファイルの置き換えとして送るツールバーのことである。
// 読めなかったとき・空のとき・形が合わないとき・送る本文が上限を超えるときは、何も送らず、理由をこの欄の中に示す。
export class JSONの読み込み欄 extends DivC {
    private readonly ファイル入力 = fileInput({ class: ファイル入力のクラス, accept: '.json' })
    private readonly 結果の文 = new SpanC({ class: 結果の文のクラス })

    constructor(private readonly 操作: 仕様編集の操作係) {
        super({ class: 上端の欄のクラス })
        this.ファイル入力.onFileSelected((ファイル) => this.読む(ファイル))
        const 読み込むボタン = new 押せるボタン('JSON を読み込む').onClick(() => this.ファイル入力.click())
        this.childs([読み込むボタン, this.ファイル入力, this.結果の文])
    }

    private 読む(ファイル: File): void {
        const 読み込み器 = new FileReader()
        読み込み器.onload = () => {
            if (typeof 読み込み器.result === 'string') this.取り込む(読み込み器.result)
            this.ファイル入力.clearFiles()
        }
        読み込み器.onerror = () => {
            this.結果を示す('失敗', 'ファイルを読めなかった')
            this.ファイル入力.clearFiles()
        }
        読み込み器.readAsText(ファイル)
    }

    private 取り込む(本文: string): void {
        const 解析 = JSONとして解く(本文)
        if (解析 === undefined) {
            this.結果を示す('失敗', '読み込まなかった。JSON として読めなかった')
            return
        }
        const 結果 = JSONを読み込む(解析.値)
        switch (結果.区分) {
            case '読み込める': {
                const 大きすぎる理由 = 本文が大きすぎる理由([ファイルを素データにする(結果.コマンド.新しいファイル)])
                if (大きすぎる理由 !== undefined) {
                    this.結果を示す('失敗', `読み込まなかった。${大きすぎる理由}。JSON のファイルを小さくする`)
                    return
                }
                this.操作.ファイルを置き換える(結果.コマンド)
                this.結果を示す('成功', `読み込んだ(シート ${結果.コマンド.新しいファイル.length} 枚)。編集ファイルへ送っている`)
                return
            }
            case '空':
            case '形が合わない':
                this.結果を示す('失敗', `読み込まなかった。${結果.理由}`)
                return
        }
    }

    private 結果を示す(種類: keyof typeof 結果の印.value, 文: string): void {
        this.結果の文.setAttribute(結果の印.attribute, 結果の印.value[種類])
        this.結果の文.setTextContent(文)
    }
}

// 解けなかった本文は undefined を返す。JSON の値そのものが null のときと区別するため、解けたときは値を包んで返す。
function JSONとして解く(本文: string): { readonly 値: unknown } | undefined {
    try {
        return { 値: JSON.parse(本文) }
    } catch {
        return undefined
    }
}

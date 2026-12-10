import { 幅の区分の監視係 } from './シェル/幅の区分/index.ts'
import { 型を消す } from './シェル/道具のページの契約/index.ts'
import { シェルを起動する } from './シェル/起動/シェルを起動する.ts'
import { ページのプロジェクトの控え } from './シェル/モデル/ページのプロジェクトの控え.ts'
import { 人物定義のページの登録 } from './道具のページ/人物定義/index.ts'
import { 仕様編集のページの登録 } from './道具のページ/仕様編集/index.ts'
import { 物語編集のページの登録 } from './道具のページ/物語編集/index.ts'
import { Web通信, 変更の通知の接続, 経路 } from './通信/index.ts'

// コンポジションルート。ページのプロジェクトの控えを先に作って通信の層とシェルの両方へ渡し、ブラウザの機能(fetch・WebSocket・matchMedia・確認の画面・ページの題名)を通信の層と見張りへ渡し、道具のページを登録して、シェルを起動する。
// 道具を1つ足すときに書き換えるのは、この登録の行だけである。
function 起動する(): void {
    const プロジェクトの控え = new ページのプロジェクトの控え()
    const 通信 = new Web通信((入力, 設定) => window.fetch(入力, 設定), () => プロジェクトの控え.識別子())
    const 通知の接続先 = `${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}${経路.変更の通知}`
    const 接続 = new 変更の通知の接続(通知の接続先, (url) => new WebSocket(url))
    const 見張り = new 幅の区分の監視係((条件) => window.matchMedia(条件))
    const 題名を置く = (題名: string): void => {
        document.title = 題名
    }
    シェルを起動する({ 通信, 接続, 見張り, 確認: (文) => window.confirm(文), 題名を置く }, プロジェクトの控え, [
        型を消す(仕様編集のページの登録),
        型を消す(物語編集のページの登録),
        型を消す(人物定義のページの登録),
    ])
}

起動する()

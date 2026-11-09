import { vanillaExtractPlugin } from '@vanilla-extract/vite-plugin'
import { defineConfig } from 'vite'
import path from 'path'

// 画面はエディターのゲートウェイが配るため、開発サーバーは持たない。ビルド結果(dist)を、xtask が実行ファイルの隣の Web の画面フォルダーへ写す。
export default defineConfig({
  plugins: [vanillaExtractPlugin()],
  resolve: {
    alias: {
      'sengen-ui': path.resolve(__dirname, 'submodules/SengenUI'),
    },
  },
  build: {
    outDir: 'dist',
  },
})

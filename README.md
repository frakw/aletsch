# <img src="assets/logo.svg" width="34" height="34" align="top" alt=""> aletsch 阿萊奇備份器

把 LINE 的聊天文字備份到自己的電腦或 Android 手機。

[網站](https://aletsch.frakw.work) · [下載](https://github.com/frakw/aletsch/releases/latest) · [English](README.en.md)

<p align="center"><img src="assets/demo.svg" alt="aletsch 備份聊天的示範動畫" width="100%"></p>

適合想把 LINE 對話另外存一份，日後隨時查閱的人。在 LINE 打開一個聊天，按下「開始備份」，aletsch 會自動往上捲，把讀到的訊息存成文字檔。它不會打字，也不會傳送任何訊息。

## 備份前請先知道

- **帳號風險**：aletsch 會自動操作 LINE 的聊天畫面，可能違反 LINE 的服務條款，帳號有被限制的風險，請自行評估。
- **電腦和 iPad 的 LINE 可能缺少訊息**：aletsch 只能備份這台裝置上的 LINE 顯示得出來的內容。電腦版和 iPad 的 LINE 可能缺少整段訊息，捲到最上面也一樣。重要的聊天請從手機備份。
- **不能還原到 LINE**：備份檔是給你自己保存和查閱的。換手機請用 LINE 內建的備份。

## 支援的平台

| LINE 裝在 | 需要準備 |
|---|---|
| Windows 10/11 | 下載 aletsch 就能用 |
| Mac（Apple 晶片） | 下載 aletsch，並允許兩項系統權限 |
| Android 手機，用 App（實驗性） | Android 8 以上，不需要電腦，見 [Android App](docs/android-app.md) |
| Android 手機，接電腦 | 用 USB 接上 Windows 或 Mac 電腦，不需要 root |
| iPad（實驗性） | 用線接上 Mac，需要 Xcode 和 Apple 帳號，[步驟較多](docs/usage.md#ipad接-mac) |

不支援 iPhone 和網頁版 LINE。

## 快速開始（Windows、Mac）

1. 到[下載頁](https://github.com/frakw/aletsch/releases/latest)下載 Windows 或 Mac 版，解壓縮。
2. 在 LINE 打開要備份的聊天。
3. 打開 aletsch，按「開始備份」。
4. 等它讀完，這段時間先不要操作 LINE。
5. 按「備份列表」檢視，或到「文件」裡的 `aletsch` 資料夾打開 TXT 檔。

第一次開啟時，系統可能會擋下程式，處理方式見[使用說明](docs/usage.md)。Android 和 iPad 請先看各自的步驟：[Android App](docs/android-app.md)、[Android 接電腦](docs/usage.md#android-手機接電腦)、[iPad](docs/usage.md#ipad接-mac)。

## 備份了什麼

- **有**：文字訊息、傳送者、日期和時間，存成 TXT 和 JSON 兩個檔案。
- **沒有**：照片、影片、貼圖和檔案本身，只會在原本的位置標記，例如 `[照片]`。
- **可以另外保留聊天畫面（截圖）**：照片原檔過期後，只要 LINE 還看得到縮圖，就能把縮圖留下來，但救不回原圖。Android App 和 iPad 不支援。[怎麼開啟](docs/usage.md#保留聊天畫面)
- 一次備份一個聊天。

看看[備份檔的範例](examples/)。

- 備份檔會寫明讀到哪一天，以及哪裡可能少了訊息。

## 隱私

備份檔存在你的電腦或手機，aletsch 預設不會上傳聊天內容。檔案沒有加密，拿到的人都能打開；如果放在會自動同步到雲端的資料夾，檔案也會跟著上傳。詳見[隱私與安全](docs/privacy.md)。

## 更多文件

- [使用說明](docs/usage.md)：各平台的步驟、常用選項、很長的聊天怎麼備份
- [Android App](docs/android-app.md)：下載、安裝和使用
- [隱私與安全](docs/privacy.md)
- [準確度與已知限制](docs/accuracy.md)
- [辨識模式](docs/picture-mode.md)（實驗性）：只看畫面截圖來備份
- [更新紀錄](CHANGELOG.md)

## 授權

[MIT](LICENSE)。這是個人專案，與 LINE 公司無關。

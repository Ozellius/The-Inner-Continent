Map Display Test v2, Electron version
=====================================

The same page as the browser test (v2: height tiles shaded by the graphics card, smooth
contours, edge smoothing, scale bar), running inside Electron:
- the engine is the Chromium bundled with the app, the same for every player;
- tiles are written to and read back from real files on disk.

How to run (Windows or Linux)
1. Install Node.js (the LTS version) from https://nodejs.org if it is not installed yet.
2. Open a terminal in this folder (on Windows: right-click the folder, "Open in Terminal").
3. Type:   npm install      (downloads Electron, about 100 MB, once)
4. Type:   npm start
5. Click "Run 2D test", wait about 50 seconds, then "Run 3D test" (20 seconds).
6. Click "Copy results" and paste the text in the chat.

F12 opens the developer tools if something looks wrong; any red line in the Console tab helps.
Tiles are stored in the app's data folder (on Windows: %APPDATA%\map-display-test-electron\tilecache_100km).

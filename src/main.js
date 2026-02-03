/**
 * The entry point of the application.
 */
window.addEventListener("DOMContentLoaded", () => {
  const startBtn = document.getElementById("start-btn");
  const stopBtn = document.getElementById("stop-btn");
  const statusDiv = document.getElementById("status");
  const iframe = document.getElementById("oxdraw-frame");
  const fileInput = document.getElementById("file-input");
  const portInput = document.getElementById("port-input");

  startBtn.addEventListener("click", async () => {
    const filePath = fileInput.value.trim() || "/Users/wzy/01-note/20-Infrastructure/00-系统架构/network-flow.mmd";
    const port = parseInt(portInput.value) || 5151;

    statusDiv.textContent = "正在启动 oxdraw...";

    try {
      const result = await window.__TAURI_INVOKE__("start_oxdraw", {
        filePath,
        port,
      });

      statusDiv.textContent = result;
      statusDiv.className = "status success";

      setTimeout(() => {
        iframe.src = `http://127.0.0.1:${port}`;
      }, 2000);
    } catch (error) {
      statusDiv.textContent = `错误: ${error}`;
      statusDiv.className = "status error";
    }
  });

  stopBtn.addEventListener("click", async () => {
    try {
      const result = await window.__TAURI_INVOKE__("stop_oxdraw");
      statusDiv.textContent = result;
      statusDiv.className = "status success";
      iframe.src = "about:blank";
    } catch (error) {
      statusDiv.textContent = `错误: ${error}`;
      statusDiv.className = "status error";
    }
  });

  async function checkStatus() {
    try {
      const isRunning = await window.__TAURI_INVOKE__("is_oxdraw_running");
      if (isRunning) {
        statusDiv.textContent = "oxdraw 正在运行";
        statusDiv.className = "status success";
        const port = parseInt(portInput.value) || 5151;
        if (iframe.src === "about:blank" || iframe.src === "") {
          iframe.src = `http://127.0.0.1:${port}`;
        }
      }
    } catch (error) {
      console.error("检查状态失败:", error);
    }
  }

  checkStatus();
});
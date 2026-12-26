import { getUserId } from "./main.js";

if (!getUserId()) {
    window.location.href = "index.html";
}

let loginEl = document.querySelector(".user_login");
let roleEl = document.querySelector(".profile_role");
let logoutBtn = document.querySelector(".btn_logout");

let login = localStorage.getItem("login") || "";
let roleId = Number(localStorage.getItem("role_id"));

if (loginEl) loginEl.textContent = login;
if (roleEl) roleEl.textContent = roleId === 2 ? "Admin" : "User";

if (logoutBtn) {
    logoutBtn.addEventListener("click", () => {
        localStorage.removeItem("user_id");
        localStorage.removeItem("role_id");
        localStorage.removeItem("login");
        window.location.href = "index.html";
    });
}
import { API_URL, getUserId } from "./main.js";

if (!getUserId()) {
    window.location.href = "index.html";
}

let params = new URLSearchParams(window.location.search);
let reqId = params.get("id");

if (!reqId) {
    window.location.href = "requests.html";
}

async function loadRequest() {
    let response = await fetch(API_URL + "/requests/" + reqId);
    if (!response.ok) {
        alert("Request not found");
        window.location.href = "requests.html";
        return;
    }

    let req = await response.json();

    let titleEl = document.querySelector(".req_title");
    let descEl = document.querySelector(".req_desc");
    let priorityEl = document.querySelector(".req_priority");
    let statusEl = document.querySelector(".req_status");

    if (titleEl) titleEl.textContent = req.title || "";
    if (descEl) descEl.textContent = req.description || "";
    if (priorityEl) priorityEl.textContent = req.priority || "";
    if (statusEl) statusEl.textContent = req.status || "";
}

loadRequest();
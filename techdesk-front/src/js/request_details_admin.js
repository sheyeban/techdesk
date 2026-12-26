import { API_URL, getUserId } from "./main.js";

if (!getUserId()) {
    window.location.href = "index.html";
}

let params = new URLSearchParams(window.location.search);
let reqId = params.get("id");

if (!reqId) {
    window.location.href = "requests.html";
}

let statusSelect = document.querySelector("select");
let saveBtn = document.querySelector(".save_btn") || document.querySelector("button");
let deleteBtn = document.querySelector(".delete_btn");

let currentRequest = null;

async function loadRequest() {
    let response = await fetch(API_URL + "/requests/" + reqId);
    if (!response.ok) {
        alert("Request not found");
        window.location.href = "requests.html";
        return;
    }

    currentRequest = await response.json();

    let titleEl = document.querySelector(".req_title");
    let descEl = document.querySelector(".req_desc");
    let priorityEl = document.querySelector(".req_priority");
    let statusEl = document.querySelector(".req_status");

    if (titleEl) titleEl.textContent = currentRequest.title || "";
    if (descEl) descEl.textContent = currentRequest.description || "";
    if (priorityEl) priorityEl.textContent = currentRequest.priority || "";
    if (statusEl) statusEl.textContent = currentRequest.status || "";
    if (statusSelect) statusSelect.value = currentRequest.status || "New";
}

if (saveBtn) {
    saveBtn.addEventListener("click", async () => {
        if (!currentRequest) return;

        let newStatus = statusSelect ? statusSelect.value : currentRequest.status;

        let response = await fetch(API_URL + "/requests/" + reqId, {
            method: "PUT",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify({
                user_id: currentRequest.user_id,
                equipment_id: currentRequest.equipment_id,
                title: currentRequest.title,
                description: currentRequest.description,
                priority: currentRequest.priority,
                status: newStatus
            })
        });

        if (response.ok) {
            alert("Status updated!");
            loadRequest();
        } else {
            alert("Error updating request");
        }
    });
}

if (deleteBtn) {
    deleteBtn.addEventListener("click", async () => {
        if (!confirm("Delete this request?")) return;

        let response = await fetch(API_URL + "/requests/" + reqId, {
            method: "DELETE"
        });

        if (response.ok) {
            window.location.href = "requests.html";
        } else {
            alert("Error deleting request");
        }
    });
}

loadRequest();
import { API_URL, getUserId } from "./main.js";

if (!getUserId()) {
    window.location.href = "index.html";
}

let params = new URLSearchParams(window.location.search);
let eqId = params.get("id");

if (!eqId) {
    window.location.href = "equipment.html";
}

let editLink = document.querySelector(".edit_btn");
let deleteBtn = document.querySelector(".delete_btn");

async function loadDetails() {
    let response = await fetch(API_URL + "/equipment/" + eqId);
    if (!response.ok) {
        alert("Equipment not found");
        window.location.href = "equipment.html";
        return;
    }

    let item = await response.json();

    let invBlock = document.querySelector(".eq_inv");
    let typeBlock = document.querySelector(".eq_type");
    let roomBlock = document.querySelector(".eq_room");
    let statusBlock = document.querySelector(".eq_status");

    if (invBlock) invBlock.textContent = item.inv_number || item.inv || "";
    if (typeBlock) typeBlock.textContent = item.eq_type || item.type || "";
    if (roomBlock) roomBlock.textContent = item.room || "";
    if (statusBlock) statusBlock.textContent = item.status || "";

    if (editLink) {
        editLink.href = "equipment_form.html?id=" + eqId;
    }
}

if (deleteBtn) {
    deleteBtn.addEventListener("click", async () => {
        if (!confirm("Delete this equipment?")) return;

        let response = await fetch(API_URL + "/equipment/" + eqId, {
            method: "DELETE"
        });

        if (response.ok) {
            window.location.href = "equipment.html";
        } else {
            alert("Error deleting equipment");
        }
    });
}

loadDetails();
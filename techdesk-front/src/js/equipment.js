import { API_URL, getUserId } from "./main.js";

if (!getUserId()) {
    window.location.href = "index.html";
}

let listArea = document.querySelector(".list_area");
let selects = document.querySelectorAll("select");
let typeSelect = selects[0];
let statusSelect = selects[1];

let allEquipment = [];

async function loadEquipment() {
    let response = await fetch(API_URL + "/equipment");
    if (response.ok) {
        allEquipment = await response.json();
        renderEquipment(allEquipment);
    }
}

function renderEquipment(items) {
    listArea.innerHTML = "";

    for (let item of items) {
        listArea.insertAdjacentHTML("beforeend", `
            <a href="equipment_details.html?id=${item.id}" class="table_row">
                <p class="col_inv">${item.inv_number || item.inv}</p>
                <p class="col_type">${item.eq_type || item.type}</p>
                <p class="col_room">${item.room}</p>
                <p class="col_status">${item.status}</p>
            </a>
        `);
    }
}

function applyFilters() {
    let selectedType = typeSelect ? typeSelect.value : "";
    let selectedStatus = statusSelect ? statusSelect.value : "";

    let filtered = allEquipment.filter(item => {
        let matchType = !selectedType || selectedType === "all" || (item.eq_type || item.type) === selectedType;
        let matchStatus = !selectedStatus || selectedStatus === "all" || item.status === selectedStatus;
        return matchType && matchStatus;
    });

    renderEquipment(filtered);
}

if (typeSelect) {
    typeSelect.addEventListener("change", applyFilters);
}

if (statusSelect) {
    statusSelect.addEventListener("change", applyFilters);
}

loadEquipment();
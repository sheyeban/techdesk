import { API_URL } from "./main.js";

let signUpBtn = document.querySelector(".btn_sign_up");

if (signUpBtn) {
    signUpBtn.addEventListener("click", async () => {
        let login = document.querySelector(".login").value.trim();
        let password = document.querySelector(".password").value.trim();

        if (!login || !password) {
            alert("Enter login and password");
            return;
        }

        let response = await fetch(API_URL + "/sign_up", {
            method: "POST",
            headers: {
                "Content-Type": "application/json"
            },
            body: JSON.stringify({
                login: login,
                password: password
            })
        });

        if (response.ok) {
            alert("Account created!");
            window.location.href = "index.html";
        } else {
            alert("This login is already taken");
        }
    });
}
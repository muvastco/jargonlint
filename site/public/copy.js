const button = document.querySelector(".copy");
const label = button.querySelector("span");
const copied = document.querySelector(".copied");
const code = document.querySelector(".install code");
let wait;

if (navigator.clipboard) {
  button.hidden = false;
}

button.addEventListener("click", async () => {
  let text = "Copied";
  try {
    await navigator.clipboard.writeText(code.textContent);
  } catch {
    text = "Not copied";
  }
  label.textContent = text;
  copied.textContent = text;
  clearTimeout(wait);
  wait = setTimeout(() => {
    label.textContent = "Copy";
    copied.textContent = "";
  }, 2000);
});

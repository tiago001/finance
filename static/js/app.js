let graph
let graphBalance

function initTooltips() {
    var tooltipTriggerList = [].slice.call(document.querySelectorAll('[data-bs-toggle="tooltip"]'))
    tooltipTriggerList.map(function (tooltipTriggerEl) {
        return new bootstrap.Tooltip(tooltipTriggerEl)
    })
}

// Use it on every text that goes into an HTML string, in the content or inside
// a quoted attribute. Text inside an onclick is not safe even with it: put the
// text in a data- attribute and read it with this.dataset.
function escape_html(text){
    const entities = {'&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;'}
    return String(text ?? "").replace(/[&<>"']/g, (c) => entities[c])
}

// Sends a change to the server and tells the user whether it was saved.
// Resolves to true only when the server accepted it.
function send_change(url, params, successMessage, errorMessage){
    return fetch(url + "?" + new URLSearchParams(params), {method: "POST", redirect: 'follow'})
        .then((response) => {
            if (response.redirected) { // session expired
                window.location.href = response.url
                return false
            }
            if (!response.ok) {
                mensagemErro(errorMessage)
                return false
            }
            mensagemSucesso(successMessage)
            return true
        })
        .catch((error) => {
            console.warn(error)
            mensagemErro(errorMessage)
            return false
        })
}

function edit_expense(id){
    send_change("edit_expense", {
        "id": id,
        "name": document.getElementsByClassName("editnome")[0].value,
        "value": document.getElementsByClassName("editmoney_value")[0].value,
        "category_id": document.getElementsByClassName("editcategory")[0].value,
        "date": document.getElementsByClassName("editdate")[0].value
    }, 'Despesa alterada com sucesso', 'Erro ao alterar despesa')
    .then((saved) => { if (saved) search_expenses() })
}

function delete_expense(id){
    send_change("delete_expense", {"id": id}, 'Despesa deletada com sucesso', 'Erro ao deletar despesa')
    .then((saved) => { if (saved) search_expenses() })
}

// Lets the user edit the name and value directly in the expense list. If the
// change is not saved, the text goes back to what it was.
function init_inline_edit(){
    $('.name, .valor').on('focus', function(e){
        e.target.originalText = e.target.textContent
    })

    $('.name').on('blur', function(e){
        const name = e.target.textContent.trim()
        if (name != e.target.originalText.trim()) {
            save_inline_edit(e.target, {"name": name})
        }
    })

    $('.valor').on('blur', function(e){
        const value = parse_money(e.target.textContent)
        if (!isNaN(value) && value != parse_money(e.target.originalText)) {
            e.target.textContent = value.toLocaleString('pt-BR', { minimumFractionDigits: 2, maximumFractionDigits: 2 })
            save_inline_edit(e.target, {"value": value.toFixed(2)})
        }
    })
}

function save_inline_edit(element, change){
    const originalText = element.originalText

    send_change("edit_expense", {"id": element.getAttribute("expense"), ...change},
        'Despesa salva com sucesso', 'Erro ao salvar despesa')
    .then((saved) => { if (!saved) element.textContent = originalText })
}

// "1.234,56" -> 1234.56
function parse_money(text){
    return parseFloat(text.trim().replace(/\./g, '').replace(',', '.'))
}

function open_edit_expense(id){
    var exampleModal = document.getElementById('exampleModal')
    var modalTitle = exampleModal.querySelector('.modal-title')

    modalTitle.textContent = 'Editar despesa'

    $(".modal-body").html("")
    $(".modal-body").load("editexpense?id="+id)

    $(".modal-footer .btn-danger").show()
    $(".modal-footer .btn-primary").show()
    
    $(".modal .btn-primary")[0].setAttribute('onclick',`edit_expense(${id})`)
    $(".modal .btn-danger")[0].setAttribute('onclick',`delete_expense(${id})`)
}

function mensagemSucesso(mensagem){
    Swal.fire({
        position: 'top-end',
        icon: 'success',
        title: mensagem,
        showConfirmButton: false,
        timer: 2000,
        toast: true
    })
}

function mensagemErro(mensagem){
    Swal.fire({
        position: 'top-end',
        icon: 'error',
        title: mensagem,
        showConfirmButton: false,
        timer: 2500,
        toast: true
      })
}

function searchInvestment(event){
    $(".stocks-list").load("search_investment?"+ new URLSearchParams({
        "stock": document.getElementsByClassName("stock_name")[0].value
    }))
}

document.addEventListener("keypress", function(event) {
    if (event.key === "Enter") {
        page = window.location.toString().replace(window.location.protocol + "//" + window.location.host+"/", "")
        if(page == "addexpenses") {
            save_expense();
        } else if(page == "income"){
            save_income();
        }
    }
});

$.ajaxSetup({
    beforeSend: function(xhr) {
        xhr.setRequestHeader('load-mode', 'not-extended');
    }
});

function loadPage(href, pushState){
    let url = href.replace(window.location.protocol + "//" + window.location.host, "");

    if(pushState){
        window.history.pushState(null, "Projeto Finanças", url)
    }
    
    $("#content").load(href, function(e) {
        if(e !== undefined && e.includes("/verifyaccount")){ // Verify if user was logged out
          window.location.replace(window.location.protocol + "//" + window.location.host+"/login")
        }
        initTooltips();
    })

    attSideBarMenu()
}

document.onclick = function (e) {
    e = e ||  window.event;
    var element = e.target || e.srcElement;

    var tagName = element.tagName

    if(tagName == 'BUTTON' || tagName == 'P' || tagName == 'I' || tagName == 'SPAN'){ 
        element = element.parentElement 
    }

    if (element != null && element.tagName == 'A') {
        let url = element.href;
        if(url != window.location && url != "javascript:void(0)"){
            loadPage(element.href, true);
        }
        return false; // prevent default action and stop event propagation
    }
};

window.addEventListener("popstate", function(e) {
    loadPage(location.href, false)
});

function attSideBarMenu(){
    var url = window.location + "";

    $("#sidebarnav a").each(function () {
    if($(this).hasClass("active")){
        $(this).removeClass("active");
    }
    if(this.href == url){
        $(this).addClass("active");
    }
    })
}

function isDifferentMonth(){
    d1 = new Date(document.getElementsByClassName("date1")[0].value.replace(/-/g, '\/'));
    d2 = new Date(document.getElementsByClassName("date2")[0].value.replace(/-/g, '\/'));

    return d1.getMonth() !== d2.getMonth() || d1.getFullYear() !== d2.getFullYear();
}

function getMonthsCount(){
    let d1 = new Date(document.getElementsByClassName("date1")[0].value.replace(/-/g, '\/'));
    let d2 = new Date(document.getElementsByClassName("date2")[0].value.replace(/-/g, '\/'));

    let monthsCount = Math.abs((d2.getFullYear() - d1.getFullYear()) * 12 + (d2.getMonth() - d1.getMonth())) + 1;

    return monthsCount;
}

// let installPrompt = null;
// const installButton = document.querySelector("#install");

// window.addEventListener("beforeinstallprompt", (event) => {
//     console.log(event)
//     event.preventDefault();
//     installPrompt = event;
//     installButton.removeAttribute("hidden");
// });
(() => {
  "use strict";

  const CART_KEY = "itl-quote-cart-v1";
  const state = {
    products: [],
    query: "",
    category: "",
    brand: "",
    process: "",
    type: "",
    sort: "relevance",
    cart: loadCart()
  };
  const $ = id => document.getElementById(id);
  const categoryLabels = {
    coating:"Системы нанесения краски",
    masking:"Маскировочная продукция",
    spares:"Запасные части"
  };
  const processLabels = {
    powder:"Порошковая окраска",
    liquid:"Жидкое окрашивание",
    both:"Комплектующие",multi:"Несколько процессов"
  };
  const symbols = {coating:"✣",masking:"▱",spares:"⚙"};

  function loadCart() {
    try {
      const parsed = JSON.parse(localStorage.getItem(CART_KEY) || "[]");
      return Array.isArray(parsed) ? parsed.filter(item => item && typeof item.id === "string") : [];
    } catch {
      return [];
    }
  }

  function saveCart() {
    try {
      localStorage.setItem(CART_KEY, JSON.stringify(state.cart));
    } catch {
      showToast("Браузер не разрешил сохранить запрос");
    }
    updateCartCounters();
    renderCart();
  }

  function updateCartCounters() {
    const count = state.cart.reduce((sum,item) => sum + Math.max(1,Number(item.quantity)||1),0);
    document.querySelectorAll("[data-quote-count]").forEach(node => node.textContent = String(count));
    if ($("quoteTotal")) $("quoteTotal").textContent = String(state.cart.length);
  }

  function normalize(value) {
    return String(value || "")
      .toLocaleLowerCase("ru")
      .replace(/ё/g,"е")
      .replace(/[^\p{L}\p{N}]+/gu," ")
      .trim();
  }

  function searchText(product) {
    const parts = [
      product.title,
      product.description,
      product.brand,
      product.sku,
      product.productType,
      product.categoryLabel,
      product.keywords,
      product.attributes && product.attributes.material,
      product.attributes && product.attributes.diameter_mm
    ];
    return normalize(parts.flat().filter(Boolean).join(" "));
  }

  function scoreProduct(product, query) {
    const q = normalize(query);
    if (!q) return 1;
    const title = normalize(product.title);
    const sku = normalize(product.sku);
    const brand = normalize(product.brand);
    const tokens = q.split(" ").filter(Boolean);
    const haystack = searchText(product);
    if (sku && sku === q) return 100;
    if (title === q) return 90;
    if (title.includes(q)) return 75;
    if (brand && brand === q) return 65;
    const matched = tokens.filter(token => haystack.includes(token)).length;
    if (matched === tokens.length) return 45 + matched;
    return matched > 0 ? matched * 5 : 0;
  }

  function escapeHtml(value) {
    return String(value == null ? "" : value).replace(/[&<>"']/g, character => ({
      "&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"
    })[character]);
  }

  function populateFilters() {
    const categories = [...new Set(state.products.map(item=>item.category).filter(Boolean))];
    const brands = [...new Set(state.products.map(item=>item.brand).filter(Boolean))].sort();
    const types = [...new Set(state.products.map(item=>item.productType).filter(Boolean))].sort();
    $("filterCategory").innerHTML = '<option value="">Все направления</option>' +
      categories.map(value=>'<option value="'+escapeHtml(value)+'">'+escapeHtml(categoryLabels[value]||value)+'</option>').join("");
    $("filterBrand").innerHTML = '<option value="">Все производители</option>' +
      brands.map(value=>'<option value="'+escapeHtml(value)+'">'+escapeHtml(value)+'</option>').join("");
    $("filterType").innerHTML = '<option value="">Все типы</option>' +
      types.map(value=>'<option value="'+escapeHtml(value)+'">'+escapeHtml(value)+'</option>').join("");

    const materials = [...new Set(state.products.map(item=>item.attributes && item.attributes.material).filter(Boolean))].sort();
    const material = $("filterMaterial");
    material.innerHTML = '<option value="">Все материалы</option>' +
      materials.map(value=>'<option value="'+escapeHtml(value)+'">'+escapeHtml(value)+'</option>').join("");
    material.disabled = materials.length===0;

    const diameterAvailable = state.products.some(item=>Number.isFinite(Number(item.attributes && item.attributes.diameter_mm)));
    $("diameterFrom").disabled = !diameterAvailable;
    $("diameterTo").disabled = !diameterAvailable;

    const temperatures = [...new Set(state.products.map(item=>item.attributes && item.attributes.temp_max_c).filter(value=>value!==null && value!==undefined && value!==""))].sort((a,b)=>Number(a)-Number(b));
    $("filterTemperature").innerHTML = '<option value="">Все температурные режимы</option>' +
      temperatures.map(value=>'<option value="'+escapeHtml(value)+'">До '+escapeHtml(value)+' °C</option>').join("");
    $("filterTemperature").disabled = temperatures.length===0;
  }

  function getFilteredProducts() {
    let result = state.products
      .map(product=>({product,score:scoreProduct(product,state.query)}))
      .filter(item=>item.score>0);
    if(state.category) result=result.filter(item=>item.product.category===state.category);
    if(state.brand) result=result.filter(item=>item.product.brand===state.brand);
    if(state.process) result=result.filter(item=>item.product.process===state.process || item.product.process==="both");
    if(state.type) result=result.filter(item=>item.product.productType===state.type);

    const material=$("filterMaterial").value;
    if(material) result=result.filter(item=>item.product.attributes && item.product.attributes.material===material);

    const from=Number($("diameterFrom").value);
    const to=Number($("diameterTo").value);
    if($("diameterFrom").value!=="" && Number.isFinite(from)) {
      result=result.filter(item=>Number(item.product.attributes && item.product.attributes.diameter_mm)>=from);
    }
    if($("diameterTo").value!=="" && Number.isFinite(to)) {
      result=result.filter(item=>Number(item.product.attributes && item.product.attributes.diameter_mm)<=to);
    }
    const temp=$("filterTemperature").value;
    if(temp) result=result.filter(item=>Number(item.product.attributes && item.product.attributes.temp_max_c)>=Number(temp));

    if(state.sort==="title") result.sort((a,b)=>a.product.title.localeCompare(b.product.title,"ru"));
    else if(state.sort==="brand") result.sort((a,b)=>(a.product.brand||"").localeCompare(b.product.brand||"","ru"));
    else result.sort((a,b)=>b.score-a.score || a.product.title.localeCompare(b.product.title,"ru"));
    return result.map(item=>item.product);
  }

  function renderProducts() {
    const products=getFilteredProducts();
    const grid=$("productGrid");
    $("resultCount").textContent=String(products.length);
    $("resultLabel").textContent=products.length===1?" позиция":" позиций";
    $("resultHint").textContent=state.query?"Результаты поиска: «"+state.query+"»":"Позиции и группы для подбора";

    if(!products.length) {
      grid.innerHTML='<div class="catalog-empty"><strong>Ничего не нашлось</strong><p>Попробуйте изменить запрос или сбросить часть фильтров. Можно также отправить нам артикул или описание задачи</p><button class="catalog-button" type="button" id="clearSearch">Сбросить поиск и фильтры</button></div>';
      $("clearSearch").addEventListener("click",resetFilters);
      renderActiveFilters();
      return;
    }

    grid.innerHTML=products.map(product=>{
      const inCart=state.cart.some(item=>item.id===product.id);
      const gallery=Array.isArray(product.images)&&product.images.length
        ? product.images
        : (product.image?[{src:product.image,alt:product.title}]:[]);
      const image=gallery.length
        ? '<img data-gallery-main="'+escapeHtml(product.id)+'" src="'+escapeHtml(gallery[0].src||gallery[0])+'" alt="'+escapeHtml(gallery[0].alt||product.title)+'" loading="lazy" decoding="async">'
        : '<div class="product-placeholder" aria-hidden="true">'+escapeHtml(symbols[product.category]||"+")+'</div>';
      const galleryHtml=gallery.length>1
        ? '<div class="product-gallery-thumbs" aria-label="Выбрать фотографию">'+gallery.map((item,index)=>'<button type="button" class="product-gallery-thumb'+(index===0?' active':'')+'" data-gallery-select="'+escapeHtml(product.id)+'" data-gallery-index="'+index+'" aria-label="Показать '+escapeHtml(item.label||('фото '+(index+1)))+'" aria-pressed="'+(index===0?'true':'false')+'"><img src="'+escapeHtml(item.src||item)+'" alt="" loading="lazy" decoding="async"><span>'+escapeHtml(item.label||('Фото '+(index+1)))+'</span></button>').join('')+'</div>'
        : '';
      const attributes=[];
      if(product.attributes && product.attributes.material) attributes.push(product.attributes.material);
      if(product.attributes && product.attributes.diameter_mm!==null && product.attributes.diameter_mm!==undefined) attributes.push("Диаметр "+product.attributes.diameter_mm+" мм");
      if(product.attributes && product.attributes.temp_max_c!==null && product.attributes.temp_max_c!==undefined) attributes.push("До "+product.attributes.temp_max_c+" °C");
      const attributeHtml=attributes.length
        ? '<div class="product-attributes">'+attributes.map(item=>'<span class="product-attribute">'+escapeHtml(item)+'</span>').join("")+'</div>'
        : "";
      return '<article class="product-card" data-product-id="'+escapeHtml(product.id)+'">'+
        '<div class="product-image">'+image+'<span class="product-badge">Подбор по запросу</span></div>'+
        galleryHtml+
        '<div class="product-body">'+
          '<div class="product-meta"><span>'+escapeHtml(product.categoryLabel)+'</span><span class="product-brand">'+escapeHtml(product.brand||"Интехлайн")+'</span></div>'+
          '<h2 class="product-title">'+escapeHtml(product.title)+'</h2>'+
          '<p class="product-description">'+escapeHtml(product.description)+'</p>'+
          attributeHtml+
          '<div class="product-footer"><span class="product-request-label">'+(product.sku?"Артикул "+escapeHtml(product.sku):"Артикул уточняется")+'</span>'+
          '<div class="product-actions">'+
          (inCart?'<div class="product-quantity-control" aria-label="Количество"><button type="button" data-quantity-step="-1" data-quantity-id="'+escapeHtml(product.id)+'" aria-label="Уменьшить количество">−</button><input type="number" min="1" max="999" step="1" value="'+Math.max(1,Number((state.cart.find(item=>item.id===product.id)||{}).quantity)||1)+'" data-card-quantity="'+escapeHtml(product.id)+'" aria-label="Количество для '+escapeHtml(product.title)+'"><button type="button" data-quantity-step="1" data-quantity-id="'+escapeHtml(product.id)+'" aria-label="Увеличить количество">+</button></div>':'<button type="button" class="product-add" data-add-product="'+escapeHtml(product.id)+'" aria-pressed="false">Добавить в запрос +</button>')+
          (inCart?'<button type="button" class="product-remove-inline" data-remove-product="'+escapeHtml(product.id)+'" aria-label="Убрать '+escapeHtml(product.title)+' из запроса" title="Убрать из запроса"><span aria-hidden="true">×</span><span>Убрать</span></button>':"")+
          '</div></div>'+
        '</div></article>';
    }).join("");

    grid.querySelectorAll("[data-gallery-select]").forEach(button=>{
      button.addEventListener("click",()=>{
        const product=state.products.find(item=>item.id===button.dataset.gallerySelect);
        const image=product&&Array.isArray(product.images)?product.images[Number(button.dataset.galleryIndex)]:null;
        const main=grid.querySelector('[data-gallery-main="'+button.dataset.gallerySelect+'"]');
        if(!image||!main) return;
        main.src=image.src||image;
        main.alt=image.alt||product.title;
        grid.querySelectorAll('[data-gallery-select="'+button.dataset.gallerySelect+'"]').forEach(thumb=>{
          const active=thumb===button;
          thumb.classList.toggle("active",active);
          thumb.setAttribute("aria-pressed",active?"true":"false");
        });
      });
    });
    grid.querySelectorAll("[data-add-product]").forEach(button=>{
      button.addEventListener("click",()=>addToCart(button.dataset.addProduct));
    });
    grid.querySelectorAll("[data-remove-product]").forEach(button=>{
      button.addEventListener("click",()=>removeFromCart(button.dataset.removeProduct));
    });
    grid.querySelectorAll("[data-quantity-step]").forEach(button=>{
      button.addEventListener("click",()=>{
        const input=grid.querySelector('[data-card-quantity="'+button.dataset.quantityId+'"]');
        if(!input) return;
        input.value=Math.max(1,Math.min(999,(Number(input.value)||1)+Number(button.dataset.quantityStep)));
        setCartQuantity(button.dataset.quantityId,input.value);
      });
    });
    grid.querySelectorAll("[data-card-quantity]").forEach(input=>{
      input.addEventListener("change",()=>setCartQuantity(input.dataset.cardQuantity,input.value));
      input.addEventListener("keydown",event=>{if(event.key==="Enter"){event.preventDefault();input.blur();}});
    });
    renderActiveFilters();
  }

  function renderActiveFilters() {
    const filters=[];
    if(state.query) filters.push(["Поиск: "+state.query,()=>{state.query="";$("catalogSearch").value="";syncUrl();renderProducts();}]);
    if(state.category) filters.push([categoryLabels[state.category]||state.category,()=>{state.category="";$("filterCategory").value="";renderProducts();syncUrl();}]);
    if(state.brand) filters.push([state.brand,()=>{state.brand="";$("filterBrand").value="";renderProducts();}]);
    if(state.process) filters.push([processLabels[state.process]||state.process,()=>{state.process="";$("filterProcess").value="";renderProducts();}]);
    if(state.type) filters.push([state.type,()=>{state.type="";$("filterType").value="";renderProducts();}]);
    $("activeFilters").innerHTML=filters.map((item,index)=>
      '<span class="active-chip">'+escapeHtml(item[0])+'<button type="button" data-clear-chip="'+index+'" aria-label="Убрать фильтр">×</button></span>'
    ).join("");
    $("activeFilters").querySelectorAll("[data-clear-chip]").forEach(button=>{
      const item=filters[Number(button.dataset.clearChip)];
      button.addEventListener("click",item[1]);
    });
  }

  function syncUrl() {
    const params=new URLSearchParams();
    if(state.query) params.set("q",state.query);
    if(state.category) params.set("category",state.category);
    const query=params.toString();
    history.replaceState(null,"",query?"?"+query:location.pathname);
  }

  function addToCart(id) {
    const product=state.products.find(item=>item.id===id);
    if(!product) return;
    const existing=state.cart.some(item=>item.id===id);
    if(existing) {
      showToast("Позиция уже находится в запросе");
      return;
    }
    state.cart.push({id:id,quantity:1,note:""});
    saveCart();
    renderProducts();
    showToast("Добавлено в запрос");
  }

  function setCartQuantity(id,value) {
    const item=state.cart.find(entry=>entry.id===id);
    if(!item) return;
    item.quantity=Math.max(1,Math.min(999,Math.floor(Number(value)||1)));
    saveCart();
    renderProducts();
  }

  function removeFromCart(id) {
    const exists=state.cart.some(item=>item.id===id);
    if(!exists) return;
    state.cart=state.cart.filter(item=>item.id!==id);
    saveCart();
    renderProducts();
    showToast("Позиция удалена из запроса");
  }

  function renderCart() {
    const list=$("quoteItems");
    if(!list) return;
    if(!state.cart.length) {
      list.innerHTML='<div class="quote-empty"><strong>Пока ничего не добавлено</strong>Добавьте интересующие позиции из каталога</div>';
      updateCartCounters();
      return;
    }
    list.innerHTML=state.cart.map(item=>{
      const product=state.products.find(value=>value.id===item.id);
      if(!product) return "";
      return '<article class="quote-item" data-cart-id="'+escapeHtml(item.id)+'">'+
        '<div><h3>'+escapeHtml(product.title)+'</h3><small>'+escapeHtml(product.categoryLabel)+' · '+escapeHtml(product.brand||"Производитель уточняется")+'</small>'+
        '<textarea class="quote-item-note" data-note="'+escapeHtml(item.id)+'" rows="1" placeholder="Комментарий к этой позиции">'+escapeHtml(item.note||"")+'</textarea></div>'+
        '<div class="quote-item-actions"><label class="visually-hidden" for="qty-'+escapeHtml(item.id)+'">Количество</label>'+
        '<input class="quote-qty" id="qty-'+escapeHtml(item.id)+'" data-quantity="'+escapeHtml(item.id)+'" type="number" min="1" max="999" value="'+Math.max(1,Number(item.quantity)||1)+'">'+
        '<button class="quote-remove" type="button" data-remove="'+escapeHtml(item.id)+'" aria-label="Удалить позицию">×</button></div></article>';
    }).join("");
    list.querySelectorAll("[data-quantity]").forEach(input=>input.addEventListener("change",()=>{
      const item=state.cart.find(value=>value.id===input.dataset.quantity);
      if(item){item.quantity=Math.max(1,Math.min(999,Math.floor(Number(input.value)||1)));saveCart();}
    }));
    list.querySelectorAll("[data-note]").forEach(input=>input.addEventListener("change",()=>{
      const item=state.cart.find(value=>value.id===input.dataset.note);
      if(item){item.note=input.value.trim();saveCart();}
    }));
    list.querySelectorAll("[data-remove]").forEach(button=>button.addEventListener("click",()=>{
      state.cart=state.cart.filter(value=>value.id!==button.dataset.remove);
      saveCart();renderProducts();showToast("Позиция удалена из запроса");
    }));
    updateCartCounters();
  }

  function openDrawer() {
    $("quoteDrawer").classList.add("open");
    $("drawerBackdrop").classList.add("open");
    $("quoteDrawer").setAttribute("aria-hidden","false");
    document.body.style.overflow="hidden";
    $("closeQuote").focus();
  }

  function closeDrawer() {
    $("quoteDrawer").classList.remove("open");
    $("drawerBackdrop").classList.remove("open");
    $("quoteDrawer").setAttribute("aria-hidden","true");
    document.body.style.overflow="";
  }

  function showToast(message) {
    const toast=$("catalogToast");
    toast.textContent=message;
    toast.classList.add("show");
    window.clearTimeout(showToast.timer);
    showToast.timer=window.setTimeout(()=>toast.classList.remove("show"),2300);
  }

  function buildRequest(formData) {
    const lines=[
      "Запрос на подбор с сайта Интехлайн",
      "",
      "Имя: "+(formData.get("name")||"не указано"),
      "Компания: "+(formData.get("company")||"не указана"),
      "Контакты: "+(formData.get("contact")||"не указаны"),
      "",
      "Состав запроса:"
    ];
    state.cart.forEach((item,index)=>{
      const product=state.products.find(value=>value.id===item.id);
      if(!product) return;
      lines.push((index+1)+". "+product.title);
      lines.push("   Направление: "+product.categoryLabel);
      if(product.brand) lines.push("   Производитель: "+product.brand);
      if(product.sku) lines.push("   Артикул: "+product.sku);
      lines.push("   Количество: "+Math.max(1,Number(item.quantity)||1));
      if(item.note) lines.push("   Комментарий: "+item.note);
    });
    lines.push("");
    lines.push("Общий комментарий: "+(formData.get("comment")||"нет"));
    lines.push("Источник обращения: Корзина коммерческого запроса");
    lines.push("Страница: "+window.location.href);
    return lines.join("\n");
  }

  async function copyText(value) {
    try {
      await navigator.clipboard.writeText(value);
      showToast("Состав запроса скопирован");
    } catch {
      const area=document.createElement("textarea");
      area.value=value;document.body.append(area);area.select();
      const success=document.execCommand("copy");area.remove();
      showToast(success?"Состав запроса скопирован":"Не удалось скопировать запрос");
    }
  }

  function resetFilters() {
    state.query="";state.category="";state.brand="";state.process="";state.type="";
    $("catalogSearch").value="";
    ["filterCategory","filterBrand","filterProcess","filterType","filterMaterial","filterTemperature","diameterFrom","diameterTo"].forEach(id=>{
      if($(id)) $(id).value="";
    });
    syncUrl();renderProducts();
  }

  function bindControls() {
    const params=new URLSearchParams(window.location.search);
    state.query=params.get("q")||"";
    state.category=params.get("category")||"";
    $("catalogSearch").value=state.query;

    $("catalogSearchForm").addEventListener("submit",event=>{
      event.preventDefault();
      state.query=$("catalogSearch").value.trim();syncUrl();renderProducts();
    });
    $("catalogSearch").addEventListener("input",()=>{
      state.query=$("catalogSearch").value.trim();syncUrl();renderProducts();
    });
    document.querySelectorAll("[data-search]").forEach(button=>button.addEventListener("click",()=>{
      state.query=button.dataset.search;$("catalogSearch").value=state.query;syncUrl();renderProducts();$("catalogSearch").focus();
    }));
    $("filterCategory").addEventListener("change",()=>{state.category=$("filterCategory").value;renderProducts();syncUrl();});
    $("filterBrand").addEventListener("change",()=>{state.brand=$("filterBrand").value;renderProducts();});
    $("filterProcess").addEventListener("change",()=>{state.process=$("filterProcess").value;renderProducts();});
    $("filterType").addEventListener("change",()=>{state.type=$("filterType").value;renderProducts();});
    $("sortProducts").addEventListener("change",()=>{state.sort=$("sortProducts").value;renderProducts();});
    ["filterMaterial","diameterFrom","diameterTo","filterTemperature"].forEach(id=>$(id).addEventListener("change",renderProducts));
    $("resetFilters").addEventListener("click",resetFilters);
    ["openQuoteTop","openQuoteFab"].forEach(id=>$(id).addEventListener("click",openDrawer));
    $("closeQuote").addEventListener("click",closeDrawer);
    $("drawerBackdrop").addEventListener("click",closeDrawer);
    document.addEventListener("keydown",event=>{if(event.key==="Escape")closeDrawer();});
    $("copyQuote").addEventListener("click",()=>{
      if(!state.cart.length){showToast("Сначала добавьте позиции в запрос");return;}
      copyText(buildRequest(new FormData($("quoteForm"))));
    });
    $("quoteForm").addEventListener("submit",event=>{
      event.preventDefault();
      if(!state.cart.length){showToast("Сначала добавьте позиции в запрос");return;}
      const body=buildRequest(new FormData(event.currentTarget));
      const subject="Запрос на подбор оборудования и материалов — Интехлайн";
      window.location.href="mailto:intechline@bk.ru?subject="+encodeURIComponent(subject)+"&body="+encodeURIComponent(body);
      showToast("Открываем письмо в почтовой программе");
    });
  }

  async function init() {
    bindControls();
    updateCartCounters();
    try {
      const response=await fetch("products.json",{cache:"no-store"});
      if(!response.ok) throw new Error("HTTP "+response.status);
      const data=await response.json();
      if(!Array.isArray(data.products)) throw new Error("Некорректный формат каталога");
      state.products=data.products;
      populateFilters();
      if(state.category) $("filterCategory").value=state.category;
      renderProducts();
      renderCart();
      if(new URLSearchParams(window.location.search).get("cart")==="open") openDrawer();
    } catch(error) {
      console.error("Не удалось загрузить каталог",error);
      $("productGrid").innerHTML='<div class="catalog-empty"><strong>Не удалось загрузить каталог</strong><p>Проверьте, что страница открыта через веб-сервер и файл products.json доступен</p></div>';
      $("resultCount").textContent="—";
      $("resultLabel").textContent="";
    }
  }

  init();
})();
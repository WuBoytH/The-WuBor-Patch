// Populate the sidebar
//
// This is a script, and not included directly in the page, to control the total size of the book.
// The TOC contains an entry for each page, so if each page includes a copy of the TOC,
// the total size of the page becomes O(n**2).
class MDBookSidebarScrollbox extends HTMLElement {
    constructor() {
        super();
    }
    connectedCallback() {
        this.innerHTML = '<ol class="chapter"><li class="chapter-item "><span class="chapter-link-wrapper"><a href="index.html">Introduction</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="system/system.html"><strong aria-hidden="true">1.</strong> System Changes</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="stages.html"><strong aria-hidden="true">2.</strong> Stage Changes</a><a class="chapter-fold-toggle"><div>❱</div></a></span><ol class="section"><li class="chapter-item "><span class="chapter-link-wrapper"><a href="stages/stage_list.html"><strong aria-hidden="true">2.1.</strong> Stage List</a></span></li></ol><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/legend.html"><strong aria-hidden="true">3.</strong> Character Changes</a><a class="chapter-fold-toggle"><div>❱</div></a></span><ol class="section"><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/buddy.html"><strong aria-hidden="true">3.1.</strong> Banjo &amp; Kazooie</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/bayonetta.html"><strong aria-hidden="true">3.2.</strong> Bayonetta</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/koopa.html"><strong aria-hidden="true">3.3.</strong> Bowser</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/koopajr.html"><strong aria-hidden="true">3.4.</strong> Bowser Jr.</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/master.html"><strong aria-hidden="true">3.5.</strong> Byleth</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/captain.html"><strong aria-hidden="true">3.6.</strong> Captain Falcon</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/chrom.html"><strong aria-hidden="true">3.7.</strong> Chrom</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/cloud.html"><strong aria-hidden="true">3.8.</strong> Cloud</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/kamui.html"><strong aria-hidden="true">3.9.</strong> Corrin</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/daisy.html"><strong aria-hidden="true">3.10.</strong> Daisy</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/pitb.html"><strong aria-hidden="true">3.11.</strong> Dark Pit</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/samusd.html"><strong aria-hidden="true">3.12.</strong> Dark Samus</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/diddy.html"><strong aria-hidden="true">3.13.</strong> Diddy Kong</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/donkey.html"><strong aria-hidden="true">3.14.</strong> Donkey Kong</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/mariod.html"><strong aria-hidden="true">3.15.</strong> Dr. Mario</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/duckhunt.html"><strong aria-hidden="true">3.16.</strong> Duck Hunt</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/falco.html"><strong aria-hidden="true">3.17.</strong> Falco</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/fox.html"><strong aria-hidden="true">3.18.</strong> Fox</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/ganondorf.html"><strong aria-hidden="true">3.19.</strong> Ganondorf</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/greninja.html"><strong aria-hidden="true">3.20.</strong> Greninja</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/brave.html"><strong aria-hidden="true">3.21.</strong> Hero</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/iceclimbers.html"><strong aria-hidden="true">3.22.</strong> Ice Climbers</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/ike.html"><strong aria-hidden="true">3.23.</strong> Ike</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/gaogaen.html"><strong aria-hidden="true">3.24.</strong> Incineroar</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/inkling.html"><strong aria-hidden="true">3.25.</strong> Inkling</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/shizue.html"><strong aria-hidden="true">3.26.</strong> Isabelle</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/purin.html"><strong aria-hidden="true">3.27.</strong> Jigglypuff</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/jack.html"><strong aria-hidden="true">3.28.</strong> Joker</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/demon.html"><strong aria-hidden="true">3.29.</strong> Kazuya</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/ken.html"><strong aria-hidden="true">3.30.</strong> Ken</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/dedede.html"><strong aria-hidden="true">3.31.</strong> King Dedede</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/krool.html"><strong aria-hidden="true">3.32.</strong> King K. Rool</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/kirby.html"><strong aria-hidden="true">3.33.</strong> Kirby</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/link.html"><strong aria-hidden="true">3.34.</strong> Link</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/littlemac.html"><strong aria-hidden="true">3.35.</strong> Little Mac</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/lucario.html"><strong aria-hidden="true">3.36.</strong> Lucario</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/lucas.html"><strong aria-hidden="true">3.37.</strong> Lucas</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/lucina.html"><strong aria-hidden="true">3.38.</strong> Lucina</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/luigi.html"><strong aria-hidden="true">3.39.</strong> Luigi</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/mario.html"><strong aria-hidden="true">3.40.</strong> Mario</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/marth.html"><strong aria-hidden="true">3.41.</strong> Marth</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/rockman.html"><strong aria-hidden="true">3.42.</strong> Mega Man</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/metaknight.html"><strong aria-hidden="true">3.43.</strong> Meta Knight</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/mewtwo.html"><strong aria-hidden="true">3.44.</strong> Mewtwo</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/miifighter.html"><strong aria-hidden="true">3.45.</strong> Mii Brawler</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/miigunner.html"><strong aria-hidden="true">3.46.</strong> Mii Gunner</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/miiswordsman.html"><strong aria-hidden="true">3.47.</strong> Mii Swordfighter</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/tantan.html"><strong aria-hidden="true">3.48.</strong> Min Min</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/gamewatch.html"><strong aria-hidden="true">3.49.</strong> Mr. Game &amp; Watch</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/ness.html"><strong aria-hidden="true">3.50.</strong> Ness</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/pikmin.html"><strong aria-hidden="true">3.51.</strong> Olimar</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/pacman.html"><strong aria-hidden="true">3.52.</strong> PAC-MAN</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/palutena.html"><strong aria-hidden="true">3.53.</strong> Palutena</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/peach.html"><strong aria-hidden="true">3.54.</strong> Peach</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/pichu.html"><strong aria-hidden="true">3.55.</strong> Pichu</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/pikachu.html"><strong aria-hidden="true">3.56.</strong> Pikachu</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/packun.html"><strong aria-hidden="true">3.57.</strong> Piranha Plant</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/pit.html"><strong aria-hidden="true">3.58.</strong> Pit</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/ptrainer.html"><strong aria-hidden="true">3.59.</strong> Pokémon Trainer</a><a class="chapter-fold-toggle"><div>❱</div></a></span><ol class="section"><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/pzenigame.html"><strong aria-hidden="true">3.59.1.</strong> Squirtle</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/pfushigisou.html"><strong aria-hidden="true">3.59.2.</strong> Ivysaur</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/plizardon.html"><strong aria-hidden="true">3.59.3.</strong> Charizard</a></span></li></ol><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/element.html"><strong aria-hidden="true">3.60.</strong> Pyra/Mythra</a><a class="chapter-fold-toggle"><div>❱</div></a></span><ol class="section"><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/eflame.html"><strong aria-hidden="true">3.60.1.</strong> Pyra</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/elight.html"><strong aria-hidden="true">3.60.2.</strong> Mythra</a></span></li></ol><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/robot.html"><strong aria-hidden="true">3.61.</strong> R.O.B.</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/richter.html"><strong aria-hidden="true">3.62.</strong> Richter</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/ridley.html"><strong aria-hidden="true">3.63.</strong> Ridley</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/reflet.html"><strong aria-hidden="true">3.64.</strong> Robin</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/rosetta.html"><strong aria-hidden="true">3.65.</strong> Rosalina &amp; Luma</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/roy.html"><strong aria-hidden="true">3.66.</strong> Roy</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/ryu.html"><strong aria-hidden="true">3.67.</strong> Ryu</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/samus.html"><strong aria-hidden="true">3.68.</strong> Samus</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/edge.html"><strong aria-hidden="true">3.69.</strong> Sephiroth</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/sheik.html"><strong aria-hidden="true">3.70.</strong> Sheik</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/shulk.html"><strong aria-hidden="true">3.71.</strong> Shulk</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/simon.html"><strong aria-hidden="true">3.72.</strong> Simon</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/snake.html"><strong aria-hidden="true">3.73.</strong> Snake</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/sonic.html"><strong aria-hidden="true">3.74.</strong> Sonic</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/trail.html"><strong aria-hidden="true">3.75.</strong> Sora</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/pickel.html"><strong aria-hidden="true">3.76.</strong> Steve</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/dolly.html"><strong aria-hidden="true">3.77.</strong> Terry</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/toonlink.html"><strong aria-hidden="true">3.78.</strong> Toon Link</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/murabito.html"><strong aria-hidden="true">3.79.</strong> Villager</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/wario.html"><strong aria-hidden="true">3.80.</strong> Wario</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/wiifit.html"><strong aria-hidden="true">3.81.</strong> Wii Fit Trainer</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/wolf.html"><strong aria-hidden="true">3.82.</strong> Wolf</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/yoshi.html"><strong aria-hidden="true">3.83.</strong> Yoshi</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/younglink.html"><strong aria-hidden="true">3.84.</strong> Young Link</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/narukami.html"><strong aria-hidden="true">3.85.</strong> Yu Narukami</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/zelda.html"><strong aria-hidden="true">3.86.</strong> Zelda</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="characters/szerosuit.html"><strong aria-hidden="true">3.87.</strong> Zero Suit Samus</a></span></li></ol><li class="chapter-item "><span class="chapter-link-wrapper"><span><strong aria-hidden="true">4.</strong> Item Changes</span><a class="chapter-fold-toggle"><div>❱</div></a></span><ol class="section"><li class="chapter-item "><span class="chapter-link-wrapper"><a href="items/items.html"><strong aria-hidden="true">4.1.</strong> Items</a></span></li></ol></li></ol>';
        // Set the current, active page, and reveal it if it's hidden
        let current_page = document.location.href.toString().split('#')[0].split('?')[0];
        if (current_page.endsWith('/')) {
            current_page += 'index.html';
        }
        const links = Array.prototype.slice.call(this.querySelectorAll('a'));
        const l = links.length;
        for (let i = 0; i < l; ++i) {
            const link = links[i];
            const href = link.getAttribute('href');
            if (href && !href.startsWith('#') && !/^(?:[a-z+]+:)?\/\//.test(href)) {
                link.href = path_to_root + href;
            }
            // The 'index' page is supposed to alias the first chapter in the book.
            // Check both with and without the '.html' suffix to be robust against pretty URLs
            if (link.href.replace(/\.html$/, '') === current_page.replace(/\.html$/, '')
                || i === 0
                && path_to_root === ''
                && current_page.endsWith('/index.html')) {
                link.classList.add('active');
                let parent = link.parentElement;
                while (parent) {
                    if (parent.tagName === 'LI' && parent.classList.contains('chapter-item')) {
                        parent.classList.add('expanded');
                    }
                    parent = parent.parentElement;
                }
            }
        }
        // Track and set sidebar scroll position
        this.addEventListener('click', e => {
            if (e.target.tagName === 'A') {
                const clientRect = e.target.getBoundingClientRect();
                const sidebarRect = this.getBoundingClientRect();
                sessionStorage.setItem('sidebar-scroll-offset', clientRect.top - sidebarRect.top);
            }
        }, { passive: true });
        const sidebarScrollOffset = sessionStorage.getItem('sidebar-scroll-offset');
        sessionStorage.removeItem('sidebar-scroll-offset');
        if (sidebarScrollOffset !== null) {
            // preserve sidebar scroll position when navigating via links within sidebar
            const activeSection = this.querySelector('.active');
            if (activeSection) {
                const clientRect = activeSection.getBoundingClientRect();
                const sidebarRect = this.getBoundingClientRect();
                const currentOffset = clientRect.top - sidebarRect.top;
                this.scrollTop += currentOffset - parseFloat(sidebarScrollOffset);
            }
        } else {
            // scroll sidebar to current active section when navigating via
            // 'next/previous chapter' buttons
            const activeSection = document.querySelector('#mdbook-sidebar .active');
            if (activeSection) {
                activeSection.scrollIntoView({ block: 'center' });
            }
        }
        // Toggle buttons
        const sidebarAnchorToggles = document.querySelectorAll('.chapter-fold-toggle');
        function toggleSection(ev) {
            ev.currentTarget.parentElement.parentElement.classList.toggle('expanded');
        }
        Array.from(sidebarAnchorToggles).forEach(el => {
            el.addEventListener('click', toggleSection);
        });
    }
}
window.customElements.define('mdbook-sidebar-scrollbox', MDBookSidebarScrollbox);


// ---------------------------------------------------------------------------
// Support for dynamically adding headers to the sidebar.

(function() {
    // This is used to detect which direction the page has scrolled since the
    // last scroll event.
    let lastKnownScrollPosition = 0;
    // This is the threshold in px from the top of the screen where it will
    // consider a header the "current" header when scrolling down.
    const defaultDownThreshold = 150;
    // Same as defaultDownThreshold, except when scrolling up.
    const defaultUpThreshold = 300;
    // The threshold is a virtual horizontal line on the screen where it
    // considers the "current" header to be above the line. The threshold is
    // modified dynamically to handle headers that are near the bottom of the
    // screen, and to slightly offset the behavior when scrolling up vs down.
    let threshold = defaultDownThreshold;
    // This is used to disable updates while scrolling. This is needed when
    // clicking the header in the sidebar, which triggers a scroll event. It
    // is somewhat finicky to detect when the scroll has finished, so this
    // uses a relatively dumb system of disabling scroll updates for a short
    // time after the click.
    let disableScroll = false;
    // Array of header elements on the page.
    let headers;
    // Array of li elements that are initially collapsed headers in the sidebar.
    // I'm not sure why eslint seems to have a false positive here.
    // eslint-disable-next-line prefer-const
    let headerToggles = [];
    // This is a debugging tool for the threshold which you can enable in the console.
    let thresholdDebug = false;

    // Updates the threshold based on the scroll position.
    function updateThreshold() {
        const scrollTop = window.pageYOffset || document.documentElement.scrollTop;
        const windowHeight = window.innerHeight;
        const documentHeight = document.documentElement.scrollHeight;

        // The number of pixels below the viewport, at most documentHeight.
        // This is used to push the threshold down to the bottom of the page
        // as the user scrolls towards the bottom.
        const pixelsBelow = Math.max(0, documentHeight - (scrollTop + windowHeight));
        // The number of pixels above the viewport, at least defaultDownThreshold.
        // Similar to pixelsBelow, this is used to push the threshold back towards
        // the top when reaching the top of the page.
        const pixelsAbove = Math.max(0, defaultDownThreshold - scrollTop);
        // How much the threshold should be offset once it gets close to the
        // bottom of the page.
        const bottomAdd = Math.max(0, windowHeight - pixelsBelow - defaultDownThreshold);
        let adjustedBottomAdd = bottomAdd;

        // Adjusts bottomAdd for a small document. The calculation above
        // assumes the document is at least twice the windowheight in size. If
        // it is less than that, then bottomAdd needs to be shrunk
        // proportional to the difference in size.
        if (documentHeight < windowHeight * 2) {
            const maxPixelsBelow = documentHeight - windowHeight;
            const t = 1 - pixelsBelow / Math.max(1, maxPixelsBelow);
            const clamp = Math.max(0, Math.min(1, t));
            adjustedBottomAdd *= clamp;
        }

        let scrollingDown = true;
        if (scrollTop < lastKnownScrollPosition) {
            scrollingDown = false;
        }

        if (scrollingDown) {
            // When scrolling down, move the threshold up towards the default
            // downwards threshold position. If near the bottom of the page,
            // adjustedBottomAdd will offset the threshold towards the bottom
            // of the page.
            const amountScrolledDown = scrollTop - lastKnownScrollPosition;
            const adjustedDefault = defaultDownThreshold + adjustedBottomAdd;
            threshold = Math.max(adjustedDefault, threshold - amountScrolledDown);
        } else {
            // When scrolling up, move the threshold down towards the default
            // upwards threshold position. If near the bottom of the page,
            // quickly transition the threshold back up where it normally
            // belongs.
            const amountScrolledUp = lastKnownScrollPosition - scrollTop;
            const adjustedDefault = defaultUpThreshold - pixelsAbove
                + Math.max(0, adjustedBottomAdd - defaultDownThreshold);
            threshold = Math.min(adjustedDefault, threshold + amountScrolledUp);
        }

        if (documentHeight <= windowHeight) {
            threshold = 0;
        }

        if (thresholdDebug) {
            const id = 'mdbook-threshold-debug-data';
            let data = document.getElementById(id);
            if (data === null) {
                data = document.createElement('div');
                data.id = id;
                data.style.cssText = `
                    position: fixed;
                    top: 50px;
                    right: 10px;
                    background-color: 0xeeeeee;
                    z-index: 9999;
                    pointer-events: none;
                `;
                document.body.appendChild(data);
            }
            data.innerHTML = `
                <table>
                  <tr><td>documentHeight</td><td>${documentHeight.toFixed(1)}</td></tr>
                  <tr><td>windowHeight</td><td>${windowHeight.toFixed(1)}</td></tr>
                  <tr><td>scrollTop</td><td>${scrollTop.toFixed(1)}</td></tr>
                  <tr><td>pixelsAbove</td><td>${pixelsAbove.toFixed(1)}</td></tr>
                  <tr><td>pixelsBelow</td><td>${pixelsBelow.toFixed(1)}</td></tr>
                  <tr><td>bottomAdd</td><td>${bottomAdd.toFixed(1)}</td></tr>
                  <tr><td>adjustedBottomAdd</td><td>${adjustedBottomAdd.toFixed(1)}</td></tr>
                  <tr><td>scrollingDown</td><td>${scrollingDown}</td></tr>
                  <tr><td>threshold</td><td>${threshold.toFixed(1)}</td></tr>
                </table>
            `;
            drawDebugLine();
        }

        lastKnownScrollPosition = scrollTop;
    }

    function drawDebugLine() {
        if (!document.body) {
            return;
        }
        const id = 'mdbook-threshold-debug-line';
        const existingLine = document.getElementById(id);
        if (existingLine) {
            existingLine.remove();
        }
        const line = document.createElement('div');
        line.id = id;
        line.style.cssText = `
            position: fixed;
            top: ${threshold}px;
            left: 0;
            width: 100vw;
            height: 2px;
            background-color: red;
            z-index: 9999;
            pointer-events: none;
        `;
        document.body.appendChild(line);
    }

    function mdbookEnableThresholdDebug() {
        thresholdDebug = true;
        updateThreshold();
        drawDebugLine();
    }

    window.mdbookEnableThresholdDebug = mdbookEnableThresholdDebug;

    // Updates which headers in the sidebar should be expanded. If the current
    // header is inside a collapsed group, then it, and all its parents should
    // be expanded.
    function updateHeaderExpanded(currentA) {
        // Add expanded to all header-item li ancestors.
        let current = currentA.parentElement;
        while (current) {
            if (current.tagName === 'LI' && current.classList.contains('header-item')) {
                current.classList.add('expanded');
            }
            current = current.parentElement;
        }
    }

    // Updates which header is marked as the "current" header in the sidebar.
    // This is done with a virtual Y threshold, where headers at or below
    // that line will be considered the current one.
    function updateCurrentHeader() {
        if (!headers || !headers.length) {
            return;
        }

        // Reset the classes, which will be rebuilt below.
        const els = document.getElementsByClassName('current-header');
        for (const el of els) {
            el.classList.remove('current-header');
        }
        for (const toggle of headerToggles) {
            toggle.classList.remove('expanded');
        }

        // Find the last header that is above the threshold.
        let lastHeader = null;
        for (const header of headers) {
            const rect = header.getBoundingClientRect();
            if (rect.top <= threshold) {
                lastHeader = header;
            } else {
                break;
            }
        }
        if (lastHeader === null) {
            lastHeader = headers[0];
            const rect = lastHeader.getBoundingClientRect();
            const windowHeight = window.innerHeight;
            if (rect.top >= windowHeight) {
                return;
            }
        }

        // Get the anchor in the summary.
        const href = '#' + lastHeader.id;
        const a = [...document.querySelectorAll('.header-in-summary')]
            .find(element => element.getAttribute('href') === href);
        if (!a) {
            return;
        }

        a.classList.add('current-header');

        updateHeaderExpanded(a);
    }

    // Updates which header is "current" based on the threshold line.
    function reloadCurrentHeader() {
        if (disableScroll) {
            return;
        }
        updateThreshold();
        updateCurrentHeader();
    }


    // When clicking on a header in the sidebar, this adjusts the threshold so
    // that it is located next to the header. This is so that header becomes
    // "current".
    function headerThresholdClick(event) {
        // See disableScroll description why this is done.
        disableScroll = true;
        setTimeout(() => {
            disableScroll = false;
        }, 100);
        // requestAnimationFrame is used to delay the update of the "current"
        // header until after the scroll is done, and the header is in the new
        // position.
        requestAnimationFrame(() => {
            requestAnimationFrame(() => {
                // Closest is needed because if it has child elements like <code>.
                const a = event.target.closest('a');
                const href = a.getAttribute('href');
                const targetId = href.substring(1);
                const targetElement = document.getElementById(targetId);
                if (targetElement) {
                    threshold = targetElement.getBoundingClientRect().bottom;
                    updateCurrentHeader();
                }
            });
        });
    }

    // Takes the nodes from the given head and copies them over to the
    // destination, along with some filtering.
    function filterHeader(source, dest) {
        const clone = source.cloneNode(true);
        clone.querySelectorAll('mark').forEach(mark => {
            mark.replaceWith(...mark.childNodes);
        });
        dest.append(...clone.childNodes);
    }

    // Scans page for headers and adds them to the sidebar.
    document.addEventListener('DOMContentLoaded', function() {
        const activeSection = document.querySelector('#mdbook-sidebar .active');
        if (activeSection === null) {
            return;
        }

        const main = document.getElementsByTagName('main')[0];
        headers = Array.from(main.querySelectorAll('h2, h3, h4, h5, h6'))
            .filter(h => h.id !== '' && h.children.length && h.children[0].tagName === 'A');

        if (headers.length === 0) {
            return;
        }

        // Build a tree of headers in the sidebar.

        const stack = [];

        const firstLevel = parseInt(headers[0].tagName.charAt(1));
        for (let i = 1; i < firstLevel; i++) {
            const ol = document.createElement('ol');
            ol.classList.add('section');
            if (stack.length > 0) {
                stack[stack.length - 1].ol.appendChild(ol);
            }
            stack.push({level: i + 1, ol: ol});
        }

        // The level where it will start folding deeply nested headers.
        const foldLevel = 3;

        for (let i = 0; i < headers.length; i++) {
            const header = headers[i];
            const level = parseInt(header.tagName.charAt(1));

            const currentLevel = stack[stack.length - 1].level;
            if (level > currentLevel) {
                // Begin nesting to this level.
                for (let nextLevel = currentLevel + 1; nextLevel <= level; nextLevel++) {
                    const ol = document.createElement('ol');
                    ol.classList.add('section');
                    const last = stack[stack.length - 1];
                    const lastChild = last.ol.lastChild;
                    // Handle the case where jumping more than one nesting
                    // level, which doesn't have a list item to place this new
                    // list inside of.
                    if (lastChild) {
                        lastChild.appendChild(ol);
                    } else {
                        last.ol.appendChild(ol);
                    }
                    stack.push({level: nextLevel, ol: ol});
                }
            } else if (level < currentLevel) {
                while (stack.length > 1 && stack[stack.length - 1].level > level) {
                    stack.pop();
                }
            }

            const li = document.createElement('li');
            li.classList.add('header-item');
            li.classList.add('expanded');
            if (level < foldLevel) {
                li.classList.add('expanded');
            }
            const span = document.createElement('span');
            span.classList.add('chapter-link-wrapper');
            const a = document.createElement('a');
            span.appendChild(a);
            a.href = '#' + header.id;
            a.classList.add('header-in-summary');
            filterHeader(header.children[0], a);
            a.addEventListener('click', headerThresholdClick);
            const nextHeader = headers[i + 1];
            if (nextHeader !== undefined) {
                const nextLevel = parseInt(nextHeader.tagName.charAt(1));
                if (nextLevel > level && level >= foldLevel) {
                    const toggle = document.createElement('a');
                    toggle.classList.add('chapter-fold-toggle');
                    toggle.classList.add('header-toggle');
                    toggle.addEventListener('click', () => {
                        li.classList.toggle('expanded');
                    });
                    const toggleDiv = document.createElement('div');
                    toggleDiv.textContent = '❱';
                    toggle.appendChild(toggleDiv);
                    span.appendChild(toggle);
                    headerToggles.push(li);
                }
            }
            li.appendChild(span);

            const currentParent = stack[stack.length - 1];
            currentParent.ol.appendChild(li);
        }

        const onThisPage = document.createElement('div');
        onThisPage.classList.add('on-this-page');
        onThisPage.append(stack[0].ol);
        const activeItemSpan = activeSection.parentElement;
        activeItemSpan.after(onThisPage);
    });

    document.addEventListener('DOMContentLoaded', reloadCurrentHeader);
    document.addEventListener('scroll', reloadCurrentHeader, { passive: true });
})();


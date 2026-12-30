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
        this.innerHTML = '<ol class="chapter"><li class="chapter-item "><span class="chapter-link-wrapper"><a href="index.html">What qrace is</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="installing.html"><strong aria-hidden="true">1.</strong> Installing</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="how-it-works.html"><strong aria-hidden="true">2.</strong> How it works together</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tutorial.html"><strong aria-hidden="true">3.</strong> A quantum computer on your laptop</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="languages.html"><strong aria-hidden="true">4.</strong> What each language can do</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="moving-from-tergite-backend.html"><strong aria-hidden="true">5.</strong> Moving from tergite-backend</a></span></li><li class="chapter-item "><li class="part-title">The components</li></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/design.html"><strong aria-hidden="true">6.</strong> qrace-sdk: circuits</a><a class="chapter-fold-toggle"><div>❱</div></a></span><ol class="section"><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/getting-started.html"><strong aria-hidden="true">6.1.</strong> Getting started</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/tutorial.html"><strong aria-hidden="true">6.2.</strong> Tutorial</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/running-on-a-backend.html"><strong aria-hidden="true">6.3.</strong> Running on a backend</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/running-on-hardware.html"><strong aria-hidden="true">6.4.</strong> Running on hardware</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><span><strong aria-hidden="true">6.5.</strong> Reference</span><a class="chapter-fold-toggle"><div>❱</div></a></span><ol class="section"><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/circuit.html"><strong aria-hidden="true">6.5.1.</strong> Circuits</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/algorithms.html"><strong aria-hidden="true">6.5.2.</strong> Ready-made circuits</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/evaluation.html"><strong aria-hidden="true">6.5.3.</strong> What a program comes to</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/simulator.html"><strong aria-hidden="true">6.5.4.</strong> Simulating</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/observables.html"><strong aria-hidden="true">6.5.5.</strong> Observables</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/transpiler.html"><strong aria-hidden="true">6.5.6.</strong> Fitting a circuit to a device</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/provider.html"><strong aria-hidden="true">6.5.7.</strong> Sending jobs to a backend</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/drawing.html"><strong aria-hidden="true">6.5.8.</strong> Drawing</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/cli.html"><strong aria-hidden="true">6.5.9.</strong> The qrace command</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/c.html"><strong aria-hidden="true">6.5.10.</strong> C ABI</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/javascript.html"><strong aria-hidden="true">6.5.11.</strong> JavaScript and TypeScript</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/csharp.html"><strong aria-hidden="true">6.5.12.</strong> C#</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/java.html"><strong aria-hidden="true">6.5.13.</strong> Java</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/cpp.html"><strong aria-hidden="true">6.5.14.</strong> C++</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/swift.html"><strong aria-hidden="true">6.5.15.</strong> Swift</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/python.html"><strong aria-hidden="true">6.5.16.</strong> Python</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/ruby.html"><strong aria-hidden="true">6.5.17.</strong> Ruby</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/dart.html"><strong aria-hidden="true">6.5.18.</strong> Dart</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/r.html"><strong aria-hidden="true">6.5.19.</strong> R</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="sdk/reference/go.html"><strong aria-hidden="true">6.5.20.</strong> Go</a></span></li></ol></li></ol><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/design.html"><strong aria-hidden="true">7.</strong> qrace-control: pulses</a><a class="chapter-fold-toggle"><div>❱</div></a></span><ol class="section"><li class="chapter-item "><span class="chapter-link-wrapper"><span><strong aria-hidden="true">7.1.</strong> Reference</span><a class="chapter-fold-toggle"><div>❱</div></a></span><ol class="section"><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/openqasm.html"><strong aria-hidden="true">7.1.1.</strong> OpenQASM 3</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/errors.html"><strong aria-hidden="true">7.1.2.</strong> What a program is refused for</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/schedule.html"><strong aria-hidden="true">7.1.3.</strong> Schedule</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/device-configuration.html"><strong aria-hidden="true">7.1.4.</strong> Device configuration</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/timed-schedule.html"><strong aria-hidden="true">7.1.5.</strong> Timed schedule</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/qblox-compiler.html"><strong aria-hidden="true">7.1.6.</strong> Qblox compiler</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/qblox-cluster.html"><strong aria-hidden="true">7.1.7.</strong> Qblox cluster</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/q1asm.html"><strong aria-hidden="true">7.1.8.</strong> Q1 assembler</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/spi-rack.html"><strong aria-hidden="true">7.1.9.</strong> Qblox SPI rack</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/datasets.html"><strong aria-hidden="true">7.1.10.</strong> Datasets</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/twin.html"><strong aria-hidden="true">7.1.11.</strong> Twin</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/python.html"><strong aria-hidden="true">7.1.12.</strong> Python</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/go.html"><strong aria-hidden="true">7.1.13.</strong> Go</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/javascript.html"><strong aria-hidden="true">7.1.14.</strong> JavaScript and TypeScript</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/cpp.html"><strong aria-hidden="true">7.1.15.</strong> C++</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/csharp.html"><strong aria-hidden="true">7.1.16.</strong> C#</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/java.html"><strong aria-hidden="true">7.1.17.</strong> Java</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/swift.html"><strong aria-hidden="true">7.1.18.</strong> Swift</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/r.html"><strong aria-hidden="true">7.1.19.</strong> R</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/dart.html"><strong aria-hidden="true">7.1.20.</strong> Dart</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/ruby.html"><strong aria-hidden="true">7.1.21.</strong> Ruby</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/c-abi.html"><strong aria-hidden="true">7.1.22.</strong> C ABI</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="control/reference/bindgen.html"><strong aria-hidden="true">7.1.23.</strong> Wrapper generator</a></span></li></ol></li></ol><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/design.html"><strong aria-hidden="true">8.</strong> qrace-tuner: calibration</a><a class="chapter-fold-toggle"><div>❱</div></a></span><ol class="section"><li class="chapter-item "><span class="chapter-link-wrapper"><span><strong aria-hidden="true">8.1.</strong> Reference</span><a class="chapter-fold-toggle"><div>❱</div></a></span><ol class="section"><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/reference/session.html"><strong aria-hidden="true">8.1.1.</strong> Session</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/reference/c-abi.html"><strong aria-hidden="true">8.1.2.</strong> C ABI</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/reference/wrappers.html"><strong aria-hidden="true">8.1.3.</strong> Python and Go</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/reference/cpp.html"><strong aria-hidden="true">8.1.4.</strong> C++</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/reference/csharp.html"><strong aria-hidden="true">8.1.5.</strong> C#</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/reference/dart.html"><strong aria-hidden="true">8.1.6.</strong> Dart</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/reference/java.html"><strong aria-hidden="true">8.1.7.</strong> Java</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/reference/javascript.html"><strong aria-hidden="true">8.1.8.</strong> JavaScript and TypeScript</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/reference/r.html"><strong aria-hidden="true">8.1.9.</strong> R</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/reference/ruby.html"><strong aria-hidden="true">8.1.10.</strong> Ruby</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/reference/swift.html"><strong aria-hidden="true">8.1.11.</strong> Swift</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/reference/datasets.html"><strong aria-hidden="true">8.1.12.</strong> Datasets</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/reference/fitting.html"><strong aria-hidden="true">8.1.13.</strong> Fitting</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/reference/clifford.html"><strong aria-hidden="true">8.1.14.</strong> Cliffords</a></span></li></ol><li class="chapter-item "><span class="chapter-link-wrapper"><span><strong aria-hidden="true">8.2.</strong> Nodes</span><a class="chapter-fold-toggle"><div>❱</div></a></span><ol class="section"><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/resonator-spectroscopy.html"><strong aria-hidden="true">8.2.1.</strong> resonator_spectroscopy</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/qubit-01-spectroscopy.html"><strong aria-hidden="true">8.2.2.</strong> qubit_01_spectroscopy</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/qubit-bring-up-spectroscopy.html"><strong aria-hidden="true">8.2.3.</strong> qubit_bring_up_spectroscopy</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/rabi-oscillations.html"><strong aria-hidden="true">8.2.4.</strong> rabi_oscillations</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/ramsey-correction.html"><strong aria-hidden="true">8.2.5.</strong> ramsey_correction</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/t1.html"><strong aria-hidden="true">8.2.6.</strong> t1</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/t2.html"><strong aria-hidden="true">8.2.7.</strong> t2</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/t2-echo.html"><strong aria-hidden="true">8.2.8.</strong> t2_echo</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/motzoi-parameter.html"><strong aria-hidden="true">8.2.9.</strong> motzoi_parameter</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/n-rabi-oscillations.html"><strong aria-hidden="true">8.2.10.</strong> n_rabi_oscillations</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/all-xy.html"><strong aria-hidden="true">8.2.11.</strong> all_xy</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/resonator-spectroscopy-1.html"><strong aria-hidden="true">8.2.12.</strong> resonator_spectroscopy_1</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/punchout.html"><strong aria-hidden="true">8.2.13.</strong> punchout</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/ro-frequency-two-state-optimization.html"><strong aria-hidden="true">8.2.14.</strong> ro_frequency_two_state_optimization</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/ro-amplitude-two-state-optimization.html"><strong aria-hidden="true">8.2.15.</strong> ro_amplitude_two_state_optimization</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/qubit-12-spectroscopy.html"><strong aria-hidden="true">8.2.16.</strong> qubit_12_spectroscopy</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/rabi-oscillations-12.html"><strong aria-hidden="true">8.2.17.</strong> rabi_oscillations_12</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/ramsey-correction-12.html"><strong aria-hidden="true">8.2.18.</strong> ramsey_correction_12</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/motzoi-12-parameter.html"><strong aria-hidden="true">8.2.19.</strong> motzoi_12_parameter</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/n-rabi-12-oscillations.html"><strong aria-hidden="true">8.2.20.</strong> n_rabi_12_oscillations</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/resonator-spectroscopy-2.html"><strong aria-hidden="true">8.2.21.</strong> resonator_spectroscopy_2</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/ro-frequency-three-state-optimization.html"><strong aria-hidden="true">8.2.22.</strong> ro_frequency_three_state_optimization</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/ro-amplitude-three-state-optimization.html"><strong aria-hidden="true">8.2.23.</strong> ro_amplitude_three_state_optimization</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/three-state-discrimination.html"><strong aria-hidden="true">8.2.24.</strong> three_state_discrimination</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/randomized-benchmarking.html"><strong aria-hidden="true">8.2.25.</strong> randomized_benchmarking</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/purity-benchmarking.html"><strong aria-hidden="true">8.2.26.</strong> purity_benchmarking</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/coupler-spectroscopy.html"><strong aria-hidden="true">8.2.27.</strong> Coupler spectroscopy</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/parking.html"><strong aria-hidden="true">8.2.28.</strong> Parking</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="tuner/nodes/cz.html"><strong aria-hidden="true">8.2.29.</strong> CZ</a></span></li></ol></li></ol><li class="chapter-item "><span class="chapter-link-wrapper"><a href="backend/design.html"><strong aria-hidden="true">9.</strong> qrace-backend: jobs</a><a class="chapter-fold-toggle"><div>❱</div></a></span><ol class="section"><li class="chapter-item "><span class="chapter-link-wrapper"><a href="backend/deployment.html"><strong aria-hidden="true">9.1.</strong> Deployment</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="backend/configuration.html"><strong aria-hidden="true">9.2.</strong> Configuration</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="backend/auth.html"><strong aria-hidden="true">9.3.</strong> Access</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="backend/booking_and_queuing.html"><strong aria-hidden="true">9.4.</strong> Bookings and the queue</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="backend/how_circuits_run.html"><strong aria-hidden="true">9.5.</strong> How circuits run</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="backend/executors.html"><strong aria-hidden="true">9.6.</strong> Executors</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="backend/dispatcher.html"><strong aria-hidden="true">9.7.</strong> The dispatcher</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="backend/mss_events.html"><strong aria-hidden="true">9.8.</strong> Events to MSS</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="backend/cloud.html"><strong aria-hidden="true">9.9.</strong> Sharing through a cloud</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="backend/rewrite_gains_and_costs.html"><strong aria-hidden="true">9.10.</strong> Compared with tergite-backend</a><a class="chapter-fold-toggle"><div>❱</div></a></span><ol class="section"><li class="chapter-item "><span class="chapter-link-wrapper"><a href="backend/python_parity.html"><strong aria-hidden="true">9.10.1.</strong> In behaviour</a></span></li></ol></li></ol><li class="chapter-item "><span class="chapter-link-wrapper"><a href="cloud/design.html"><strong aria-hidden="true">10.</strong> qrace-cloud: devices shared over the internet</a><a class="chapter-fold-toggle"><div>❱</div></a></span><ol class="section"><li class="chapter-item "><span class="chapter-link-wrapper"><a href="cloud/getting-started.html"><strong aria-hidden="true">10.1.</strong> Tutorial</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="cloud/deployment.html"><strong aria-hidden="true">10.2.</strong> Deployment</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="cloud/configuration.html"><strong aria-hidden="true">10.3.</strong> Configuration</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="cloud/languages.html"><strong aria-hidden="true">10.4.</strong> In each language</a></span></li></ol><li class="chapter-item "><li class="part-title">The project</li></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="roadmap.html"><strong aria-hidden="true">11.</strong> Roadmap</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="changelog.html"><strong aria-hidden="true">12.</strong> Changelog</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="contributing/index.html"><strong aria-hidden="true">13.</strong> Contributing</a><a class="chapter-fold-toggle"><div>❱</div></a></span><ol class="section"><li class="chapter-item "><span class="chapter-link-wrapper"><a href="contributing/sdk.html"><strong aria-hidden="true">13.1.</strong> To qrace-sdk</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="contributing/control.html"><strong aria-hidden="true">13.2.</strong> To qrace-control</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="contributing/tuner.html"><strong aria-hidden="true">13.3.</strong> To qrace-tuner</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="contributing/backend.html"><strong aria-hidden="true">13.4.</strong> To qrace-backend</a></span></li><li class="chapter-item "><span class="chapter-link-wrapper"><a href="contributing/cloud.html"><strong aria-hidden="true">13.5.</strong> To qrace-cloud</a></span></li></ol><li class="chapter-item "><span class="chapter-link-wrapper"><a href="credits.html"><strong aria-hidden="true">14.</strong> Credits</a></span></li></ol>';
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


# Using the app

## Traffic and logs

Traffic history stays in memory while the app runs. It uses one-second daemon events, keeps at most 900 samples per tunnel and handles counter resets without spikes. Terminal traffic requires a terminal session started with CLI 0.116.0 or later.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/traffic-dark.png">
  <img alt="A selected tunnel with its details and incoming and outgoing traffic above the table" src="images/traffic-light.png">
</picture>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/logs-dark.png">
  <img alt="The Logs page filtered to one tunnel, with text search and follow controls" src="images/logs-light.png">
</picture>

Logs retains the latest 10,000 lines. The file tail reads at most 2 MiB at a time and follows rotation. Live events and their matching file entries appear once. The file is `tunneld.log` in the tunnel directory, alongside the `run` directory containing `tunneld.sock`.

## The menu-bar panel

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/panel-dark.png">
  <img width="340" alt="The menu-bar panel with an approval and a failed tunnel at the top, then one line per tunnel with its endpoint and switch or Stop" src="images/panel-light.png">
</picture>

The header shows how many tunnels are active and the combined traffic of the last 15 minutes. Approvals and a ready update sit above the tunnels, and a tunnel that failed moves to the top with its reason. Each tunnel takes one line: a state mark, its name, the endpoint, and its switch. A tunnel started in a terminal shows its server with a Terminal tag, and Stop in place of the switch. Twelve tunnels fit without scrolling.

## The VPN

The VPN page connects this Mac to your organization's private network through the daemon. The switch turns it on for your organization, and the first time the daemon enrolls this Mac as a device. If you belong to more than one organization, the page has an Organization picker that sets which organization's network this Mac joins. It starts on the organization the app is using, and it is locked while the VPN is on or connecting, so turn the VPN off to change it. The panel's switch joins the same organization. The page shows the device name and address, then a table of servers with each private address, whether the link is direct or relayed, the last handshake and the link's health. Healthy means a handshake in the last five minutes. The first row of the menu-bar panel has the same switch, with the address and how many servers are healthy.

The VPN needs the Reoclo helper set up for it. When it is not, the page offers Set up helper, which asks for an administrator password. A daemon from a CLI older than the VPN has no VPN routes, so the page asks you to update the CLI and the panel hides its VPN row. The app names its own profile on every VPN request, so a profile that is signed out shows Sign in to use the VPN instead of the daemon answering from another profile. The organization list loads again each time the page opens, and after a failure.

## Adding a tunnel

Pick an organization and a server, then choose one of the ports Reoclo scanned on it or type a target. For HTTPS, the form previews the hostname before you save.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/add-tunnel-dark.png">
  <img alt="The Add tunnel form with Kind, Organization, Server, Port and Domain fields and a hostname preview" src="images/add-tunnel-light.png">
</picture>

## Local HTTPS

Certificates manages the local certificate authority and the domains it may sign for. Hosts keeps the hostnames that point at your Mac.

Certificate trust accepts `.test`, `.localhost`, `.internal`, `.home.arpa`, `.example` and `.invalid`, including their subdomains. The field validates as you type, and CLI 0.116.0 enforces the same rule at the trust boundary. Public DNS domains and `.local` are rejected. Existing unsupported suffixes remain visible so you can remove them before trusting a replacement CA.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/certificates-dark.png">
  <img width="49%" alt="The Certificates view showing a trusted local CA and the domains it can sign for" src="images/certificates-light.png">
</picture>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/hosts-dark.png">
  <img width="49%" alt="The Hosts view showing the installed hosts helper and the managed hostnames" src="images/hosts-light.png">
</picture>

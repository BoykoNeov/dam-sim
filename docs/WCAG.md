# Accessibility checklist (WCAG 2.2 AA target)
- Keyboard focus visible on cards/buttons/inputs: yes (outline)
- Reduced motion respected: yes (media query)
- Touch targets >= 40px: yes
- Search input labelled: yes (aria-label)
- Canvas charts: role=img + aria-label; evidence chart label mirrors
  the live text readout after every run
- Live region: evidence results use aria-live=polite
- Keyboard shortcut: Alt+E focuses the evidence card / first action
- Language switching sets document lang for EN/ES/BG critical flows
- Remaining: full screen-reader pass on device, complete legacy-lab
  string extraction, contrast check on Boyko's phone

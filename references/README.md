# Reference images

125 images for art, modelling and rendering reference: what the planets, moons, asteroids and real
rocket hardware look like. They are **reference only**: nothing in the game loads them yet.

Photos are at most 1600 px on the long side and maps are 2048 px wide, saved as JPEG at quality 85. That's enough to
study colour, shape and detail while keeping the repo small. Follow the source links for full resolution.

## Licences

These images are **not** covered by the repository's MIT licence. Each keeps its own licence, listed below and in
[`sources.json`](sources.json):

- Public domain (NASA): 72
- Public domain: 45
- CC BY 4.0: 5
- CC BY-SA 3.0 igo: 2
- CC BY 2.0: 1

NASA material is generally not subject to copyright in the US. NASA's insignia and logos (the 'meatball' and 'worm') are
restricted and must not be copied into game art. CC BY and CC BY-SA images need attribution if their pixels end up in
a shipped asset, and CC BY-SA ones also need share-alike. Prefer the public-domain images as texture sources.

## Layout

```
solar-system/          Sun, planets, Earth limb/atmosphere shots
solar-system/moons/    major moons
solar-system/maps/     flat (equirectangular) surface maps and the Milky Way sky
asteroids-comets/      asteroids, comets, Arrokoth
spacecraft/            engines, stages, capsules, thermal, recovery, landers, structures,
                       launch, aircraft, aero-testing, cockpits
```


## Surface and sky maps (equirectangular, 2048 px wide)

| Image | What it shows | Credit | Licence |
|---|---|---|---|
| [solar-system/maps/earth-day.jpg](solar-system/maps/earth-day.jpg) | Earth day map with topography and bathymetry (equirectangular) | Reto Stöckli, NASA Earth Observatory, modified by NordNordWest ([source](https://commons.wikimedia.org/wiki/File:Blue_Marble_Next_Generation_%2B_topography_%2B_bathymetry.jpg)) | Public domain |
| [solar-system/maps/earth-night-lights.jpg](solar-system/maps/earth-night-lights.jpg) | Earth city lights at night (equirectangular) | Data: Marc Imhoff/NASA GSFC, Christopher Elvidge/NOAA NGDC; Image: Craig Mayhew and Rob... ([source](https://commons.wikimedia.org/wiki/File:Earth%27s_City_Lights_by_DMSP,_1994-1995_(large).jpg)) | Public domain |
| [solar-system/maps/jupiter.jpg](solar-system/maps/jupiter.jpg) | Jupiter cylindrical map, Cassini | NASA/JPL/Space Science Institute ([source](https://commons.wikimedia.org/wiki/File:Jupiter_Cylindrical_Map_-_Dec_2000_PIA07782.jpg)) | Public domain |
| [solar-system/maps/mars-topography.jpg](solar-system/maps/mars-topography.jpg) | Mars topography, MOLA (colour = height) | NASA / JPL / USGS ([source](https://commons.wikimedia.org/wiki/File:Mars_topography_(MOLA_dataset)_with_poles_HiRes.jpg)) | Public domain |
| [solar-system/maps/mercury.jpg](solar-system/maps/mercury.jpg) | Mercury global enhanced-colour mosaic (equirectangular) | Johns Hopkins Applied Physics Laboratory, Applied Coherent Technology Corporation ([source](https://commons.wikimedia.org/wiki/File:Mercury_MESSENGER_MDIS_Basemap_EnhancedColor_Mosaic_Global_32ppd.jpg)) | Public domain |
| [solar-system/maps/milky-way.jpg](solar-system/maps/milky-way.jpg) | Whole-sky Milky Way panorama (equirectangular skybox reference) | ESO/S. Brunier ([source](https://commons.wikimedia.org/wiki/File:ESO_-_Milky_Way.jpg)) | CC BY 4.0 |
| [solar-system/maps/pluto.jpg](solar-system/maps/pluto.jpg) | Pluto colour map, New Horizons | NASA / Johns Hopkins University Applied Physics Laboratory / Southwest Research Institute ([source](https://commons.wikimedia.org/wiki/File:Pluto_color_mapmosaic.jpg)) | Public domain |

## Major moons

| Image | What it shows | Credit | Licence |
|---|---|---|---|
| [solar-system/moons/callisto.jpg](solar-system/moons/callisto.jpg) | Callisto, Galileo | NASA/JPL/DLR(German Aerospace Center) ([source](https://commons.wikimedia.org/wiki/File:Callisto.jpg)) | Public domain |
| [solar-system/moons/deimos.jpg](solar-system/moons/deimos.jpg) | Deimos, MRO HiRISE | NASA/JPL-caltech/University of Arizona ([source](https://commons.wikimedia.org/wiki/File:Deimos-MRO.jpg)) | Public domain |
| [solar-system/moons/enceladus.jpg](solar-system/moons/enceladus.jpg) | Enceladus, Cassini | National Aeronautics and Space Administration (NASA) / Jet Propulsion Laboratory (JPL) ([source](https://commons.wikimedia.org/wiki/File:PIA17202_-_Approaching_Enceladus.jpg)) | Public domain |
| [solar-system/moons/europa.jpg](solar-system/moons/europa.jpg) | Europa, Galileo | NASA/JPL/DLR ([source](https://commons.wikimedia.org/wiki/File:Europa-moon-with-margins.jpg)) | Public domain |
| [solar-system/moons/ganymede.jpg](solar-system/moons/ganymede.jpg) | Ganymede, Juno | NASA/JPL-Caltech/SwRI/MSSS/Kevin M. Gill ([source](https://commons.wikimedia.org/wiki/File:Ganymede_-_Perijove_34_Composite.png)) | CC BY 2.0 |
| [solar-system/moons/io.jpg](solar-system/moons/io.jpg) | Io, Galileo, true colour | NASA / JPL / University of Arizona ([source](https://commons.wikimedia.org/wiki/File:Io_highest_resolution_true_color.jpg)) | Public domain |
| [solar-system/moons/phobos.jpg](solar-system/moons/phobos.jpg) | Phobos, MRO HiRISE | NASA / JPL-Caltech / University of Arizona ([source](https://commons.wikimedia.org/wiki/File:Phobos_colour_2008.jpg)) | Public domain |
| [solar-system/moons/titan.jpg](solar-system/moons/titan.jpg) | Titan's haze, Cassini, true colour | NASA/JPL-Caltech/Space Science Institute ([source](https://commons.wikimedia.org/wiki/File:Titan_in_true_color.jpg)) | Public domain |
| [solar-system/moons/triton.jpg](solar-system/moons/triton.jpg) | Triton, Voyager 2 | NASA / Jet Propulsion Lab / U.S. Geological Survey ([source](https://commons.wikimedia.org/wiki/File:Triton_moon_mosaic_Voyager_2_(large).jpg)) | Public domain |

## Sun and planets (plus Pluto and Charon)

| Image | What it shows | Credit | Licence |
|---|---|---|---|
| [solar-system/charon.jpg](solar-system/charon.jpg) | Charon, New Horizons | NASA/Johns Hopkins University Applied Physics Laboratory/Southwest Research Institute/A... ([source](https://commons.wikimedia.org/wiki/File:Charon_in_True_Color_-_High-Res.jpg)) | Public domain |
| [solar-system/earth-limb-atmosphere.jpg](solar-system/earth-limb-atmosphere.jpg) | Earth limb and atmosphere layers from orbit | NASA Earth Observatory ([source](https://commons.wikimedia.org/wiki/File:Top_of_Atmosphere.jpg)) | Public domain |
| [solar-system/earth-limb-blue.jpg](solar-system/earth-limb-blue.jpg) | Thin blue atmosphere and Moon from the ISS | NASA ([source](https://commons.wikimedia.org/wiki/File:ISS-51_Moon,_Earth%27s_limb_and_the_thin_blue_atmosphere.jpg)) | Public domain |
| [solar-system/earth-limb-twilight.jpg](solar-system/earth-limb-twilight.jpg) | Earth limb at twilight, Gemini | NASA ([source](https://commons.wikimedia.org/wiki/File:S65-34771_Earth%27s_limb_and_atmosphere_at_twilight.jpg)) | Public domain |
| [solar-system/earth.jpg](solar-system/earth.jpg) | Earth, the Blue Marble, Apollo 17 | NASA/Apollo 17 crew; taken by either Harrison Schmitt or Ron Evans ([source](https://commons.wikimedia.org/wiki/File:The_Earth_seen_from_Apollo_17.jpg)) | Public domain |
| [solar-system/jupiter-cassini.jpg](solar-system/jupiter-cassini.jpg) | Jupiter, true colour | NASA ([source](https://commons.wikimedia.org/wiki/File:Jupiter_in_true_color.jpg)) | Public domain |
| [solar-system/jupiter.jpg](solar-system/jupiter.jpg) | Jupiter, Hubble 2014 | NASA, ESA, and A. Simon (Goddard Space Flight Center) ([source](https://commons.wikimedia.org/wiki/File:Jupiter_and_its_shrunken_Great_Red_Spot.jpg)) | Public domain |
| [solar-system/mars-valles-marineris.jpg](solar-system/mars-valles-marineris.jpg) | Mars, Valles Marineris hemisphere, Viking | NASA / USGS (see PIA04304 catalog page) ([source](https://commons.wikimedia.org/wiki/File:Mars_Valles_Marineris.jpeg)) | Public domain |
| [solar-system/mars.jpg](solar-system/mars.jpg) | Mars, Rosetta OSIRIS, true colour | ESA & MPS for OSIRIS Team MPS/UPD/LAM/IAA/RSSD/INTA/UPM/DASP/IDA, CC BY-SA 3.0 IGO ([source](https://commons.wikimedia.org/wiki/File:OSIRIS_Mars_true_color.jpg)) | CC BY-SA 3.0 igo |
| [solar-system/mercury-enhanced-color.jpg](solar-system/mercury-enhanced-color.jpg) | Mercury, MESSENGER, enhanced colour (shows terrain units) | National Aeronautics and Space Administration/Johns Hopkins University Applied Physics ... ([source](https://commons.wikimedia.org/wiki/File:Mercury_in_color_-_Prockter07-edit1.jpg)) | Public domain |
| [solar-system/mercury.jpg](solar-system/mercury.jpg) | Mercury, MESSENGER, true colour | NASA/Johns Hopkins University Applied Physics Laboratory/Arizona State University/Carne... ([source](https://commons.wikimedia.org/wiki/File:Mercury_in_true_color.jpg)) | Public domain |
| [solar-system/moon-farside.jpg](solar-system/moon-farside.jpg) | Moon far side, LRO mosaic | NASA ([source](https://commons.wikimedia.org/wiki/File:Moon_farside_LRO_5000.jpg)) | Public domain |
| [solar-system/moon-nearside.jpg](solar-system/moon-nearside.jpg) | Moon near side, LRO mosaic | NASA/GSFC/Arizona State University ([source](https://commons.wikimedia.org/wiki/File:Moon_nearside_LRO_5000.jpg)) | Public domain |
| [solar-system/moon-orientale.jpg](solar-system/moon-orientale.jpg) | Moon, Mare Orientale basin, LROC WAC | NASA ([source](https://commons.wikimedia.org/wiki/File:The_Moon_showing_Mare_Orientale_(LROC_WAC_orthographic_projection).jpg)) | Public domain |
| [solar-system/neptune.jpg](solar-system/neptune.jpg) | Neptune, Voyager 2 | NASA ([source](https://commons.wikimedia.org/wiki/File:Neptune_Full.jpg)) | Public domain |
| [solar-system/pluto.jpg](solar-system/pluto.jpg) | Pluto, New Horizons, true colour | NASA/Johns Hopkins University Applied Physics Laboratory/Southwest Research Institute/A... ([source](https://commons.wikimedia.org/wiki/File:Pluto_in_True_Color_-_High-Res.jpg)) | Public domain |
| [solar-system/saturn-rings.jpg](solar-system/saturn-rings.jpg) | Saturn's ring system, annotated diagram with ring names (Cassini) | NASA/JPL ([source](https://commons.wikimedia.org/wiki/File:Saturn%27s_Rings_PIA03550.jpg)) | Public domain |
| [solar-system/saturn.jpg](solar-system/saturn.jpg) | Saturn at equinox, Cassini | NASA / JPL / Space Science Institute ([source](https://commons.wikimedia.org/wiki/File:Saturn_during_Equinox.jpg)) | Public domain |
| [solar-system/sun-sdo-composite.jpg](solar-system/sun-sdo-composite.jpg) | Sun, SDO AIA extreme-ultraviolet composite (false colour) | NASA/SDO (AIA) ([source](https://commons.wikimedia.org/wiki/File:The_Sun_by_the_Atmospheric_Imaging_Assembly_of_NASA%27s_Solar_Dynamics_Observatory_-_20100819.jpg)) | Public domain |
| [solar-system/sun-visible.jpg](solar-system/sun-visible.jpg) | Sun in white light, sunspots and limb darkening | Geoff Elston ([source](https://commons.wikimedia.org/wiki/File:Sun_white.jpg)) | CC BY 4.0 |
| [solar-system/uranus.jpg](solar-system/uranus.jpg) | Uranus, Voyager 2 | NASA/JPL-Caltech ([source](https://commons.wikimedia.org/wiki/File:Uranus2.jpg)) | Public domain |
| [solar-system/venus-clouds.jpg](solar-system/venus-clouds.jpg) | Venus cloud tops, Mariner 10, true colour | Omarius257 ([source](https://commons.wikimedia.org/wiki/File:Venus_Mariner_10_true_color.png)) | Public domain |
| [solar-system/venus-radar-surface.jpg](solar-system/venus-radar-surface.jpg) | Venus surface from Magellan radar (false colour) | NASA/JPL ([source](https://commons.wikimedia.org/wiki/File:Venus_globe.jpg)) | Public domain |

## Asteroids, comets and Kuiper-belt objects

| Image | What it shows | Credit | Licence |
|---|---|---|---|
| [asteroids-comets/arrokoth.jpg](asteroids-comets/arrokoth.jpg) | Arrokoth contact binary (Kuiper belt), New Horizons | NASA/Johns Hopkins University Applied Physics Laboratory/Southwest Research Institute/R... ([source](https://commons.wikimedia.org/wiki/File:UltimaThule_CA06_color_20190516.png)) | Public domain |
| [asteroids-comets/bennu.jpg](asteroids-comets/bennu.jpg) | Bennu rubble pile, OSIRIS-REx | NASA/Goddard/University of Arizona ([source](https://commons.wikimedia.org/wiki/File:Bennu_mosaic_OSIRIS-REx_(square).png)) | Public domain |
| [asteroids-comets/ceres.jpg](asteroids-comets/ceres.jpg) | Ceres, Dawn | Justin Cowart ([source](https://commons.wikimedia.org/wiki/File:Ceres_-_RC3_-_Haulani_Crater_(22381131691)_(cropped).jpg)) | Public domain |
| [asteroids-comets/comet-67p.jpg](asteroids-comets/comet-67p.jpg) | Comet 67P, Rosetta NavCam | ESA/Rosetta/NAVCAM, CC BY-SA IGO 3.0 ([source](https://commons.wikimedia.org/wiki/File:Comet_67P_on_19_September_2014_NavCam_mosaic.jpg)) | CC BY-SA 3.0 igo |
| [asteroids-comets/didymos-dimorphos.jpg](asteroids-comets/didymos-dimorphos.jpg) | Didymos and Dimorphos binary, DART | NASA/JH-APL/Roman Tkachenko ([source](https://commons.wikimedia.org/wiki/File:Dimorphos_and_Didymos_as_seen_by_DARTMission.png)) | Public domain |
| [asteroids-comets/dimorphos.jpg](asteroids-comets/dimorphos.jpg) | Dimorphos boulder field, DART | Eydeet, using DART's satellite imagery by NASA ([source](https://commons.wikimedia.org/wiki/File:Stacked_image_of_Dimorphos_true_orientation.jpg)) | Public domain |
| [asteroids-comets/eros.jpg](asteroids-comets/eros.jpg) | 433 Eros, NEAR Shoemaker | NASA/JPL/JHUAPL (color version published at Planetary Society) ([source](https://commons.wikimedia.org/wiki/File:Eros_-_PIA02923_(color).jpg)) | Public domain |
| [asteroids-comets/gaspra.jpg](asteroids-comets/gaspra.jpg) | 951 Gaspra, Galileo | NASA ([source](https://commons.wikimedia.org/wiki/File:951_Gaspra.jpg)) | Public domain |
| [asteroids-comets/ida-dactyl.jpg](asteroids-comets/ida-dactyl.jpg) | 243 Ida and its moon Dactyl, Galileo | NASA/JPL ([source](https://commons.wikimedia.org/wiki/File:243_Ida_large.jpg)) | Public domain |
| [asteroids-comets/itokawa.jpg](asteroids-comets/itokawa.jpg) | Itokawa, Hayabusa (peanut-shaped rubble pile) | JAXA ([source](https://commons.wikimedia.org/wiki/File:Asteroid_(25143)_Itokawa_seen_in_close-up_(eso1405b).jpg)) | CC BY 4.0 |
| [asteroids-comets/lutetia.jpg](asteroids-comets/lutetia.jpg) | 21 Lutetia, Rosetta | Credit: ESA 2010 MPS for OSIRIS Team MPS/UPD/LAM/IAA/RSSD/INTA/UPM/DASP/IDA ([source](https://commons.wikimedia.org/wiki/File:An_image_of_the_strange_asteroid_Lutetia_from_the_ESA_Rosetta_probe.jpg)) | CC BY 4.0 |
| [asteroids-comets/mathilde.jpg](asteroids-comets/mathilde.jpg) | 253 Mathilde, NEAR (very dark, large craters) | NASA ([source](https://commons.wikimedia.org/wiki/File:(253)_mathilde.jpg)) | Public domain |
| [asteroids-comets/ryugu.jpg](asteroids-comets/ryugu.jpg) | Ryugu surface close-ups during Hayabusa2 touchdown approach (ONC-W1/W2) | JAXA, Chiba Institute of Technology, University of Tokyo, Kochi University, Rikkyo Univ... ([source](https://commons.wikimedia.org/wiki/File:Images_of_asteroid_Ryugu_from_the_wide_angle_Optical_Navigation_Cameras_(ONC-W1_and_ONC-W2)_via_Hayabusa2.jpg)) | CC BY 4.0 |
| [asteroids-comets/vesta.jpg](asteroids-comets/vesta.jpg) | Vesta, Dawn, natural colour | NASA / JPL / MPS / DLR / IDA / Björn Jónsson ([source](https://commons.wikimedia.org/wiki/File:Vesta_in_natural_color.jpg)) | Public domain |

## Spacecraft and rocket hardware

| Image | What it shows | Credit | Licence |
|---|---|---|---|
| [spacecraft/aero-testing/heat-shield-tunnel-model.jpg](spacecraft/aero-testing/heat-shield-tunnel-model.jpg) | Entry capsule model in a supersonic tunnel | NASA LRC / George Homich ([source](https://images.nasa.gov/details/LRC-2012-01157)) | Public domain (NASA) |
| [spacecraft/aero-testing/launch-vehicle-model.jpg](spacecraft/aero-testing/launch-vehicle-model.jpg) | Launch vehicle model for supersonic testing | NASA LRC / George Homich LAMPS Contract ([source](https://images.nasa.gov/details/LRC-2014-01135)) | Public domain (NASA) |
| [spacecraft/aero-testing/wind-tunnel-model.jpg](spacecraft/aero-testing/wind-tunnel-model.jpg) | Vehicle model in a wind tunnel | NASA HQ / JAXA ([source](https://images.nasa.gov/details/DSC09386)) | Public domain (NASA) |
| [spacecraft/aero-testing/wind-tunnel-test-section.jpg](spacecraft/aero-testing/wind-tunnel-test-section.jpg) | Large wind tunnel test section | NASA ARC / Shaw ([source](https://images.nasa.gov/details/A71-8290)) | Public domain (NASA) |
| [spacecraft/aircraft/b52-x43-launch-aircraft.jpg](spacecraft/aircraft/b52-x43-launch-aircraft.jpg) | B-52 carrier aircraft with the X-43A stack | NASA AFRC / NASA/Jim Ross ([source](https://images.nasa.gov/details/EC04-0092-43)) | Public domain (NASA) |
| [spacecraft/aircraft/shuttle-landing-drag-chute.jpg](spacecraft/aircraft/shuttle-landing-drag-chute.jpg) | Orbiter landing with drag chute | NASA JSC ([source](https://images.nasa.gov/details/s49-s-301)) | Public domain (NASA) |
| [spacecraft/aircraft/x15.jpg](spacecraft/aircraft/x15.jpg) | X-15 rocket plane on the lakebed | NASA AFRC / NASA ([source](https://images.nasa.gov/details/EC67-1652)) | Public domain (NASA) |
| [spacecraft/capsules/apollo-cm-facility.jpg](spacecraft/capsules/apollo-cm-facility.jpg) | Apollo command module in processing | NASA JSC ([source](https://images.nasa.gov/details/S66-53655)) | Public domain (NASA) |
| [spacecraft/capsules/apollo-cm-splashdown.jpg](spacecraft/capsules/apollo-cm-splashdown.jpg) | Apollo command module after splashdown | NASA JSC ([source](https://images.nasa.gov/details/S66-22690)) | Public domain (NASA) |
| [spacecraft/capsules/apollo-csm-orbit.jpg](spacecraft/capsules/apollo-csm-orbit.jpg) | Apollo command and service module over Earth | NASA JSC ([source](https://images.nasa.gov/details/as09-24-3657)) | Public domain (NASA) |
| [spacecraft/capsules/crew-dragon-approach.jpg](spacecraft/capsules/crew-dragon-approach.jpg) | Dragon approaching the ISS docking port | NASA JSC ([source](https://images.nasa.gov/details/iss064e004637)) | Public domain (NASA) |
| [spacecraft/capsules/crew-dragon.jpg](spacecraft/capsules/crew-dragon.jpg) | Crew Dragon capsule | NASA KSC / SpaceX ([source](https://images.nasa.gov/details/KSC-20200501-PH-SPX01_0001)) | Public domain (NASA) |
| [spacecraft/capsules/gemini-nose.jpg](spacecraft/capsules/gemini-nose.jpg) | Gemini spacecraft, nose view | NASA JSC ([source](https://images.nasa.gov/details/s65-63197)) | Public domain (NASA) |
| [spacecraft/capsules/gemini-orbit.jpg](spacecraft/capsules/gemini-orbit.jpg) | Gemini spacecraft in orbit | NASA JSC ([source](https://images.nasa.gov/details/S65-28653)) | Public domain (NASA) |
| [spacecraft/capsules/mercury-capsule-recovery.jpg](spacecraft/capsules/mercury-capsule-recovery.jpg) | Mercury capsule in the water | NASA LARC / NASA ([source](https://images.nasa.gov/details/LRC-1959-B701_P-04073)) | Public domain (NASA) |
| [spacecraft/capsules/mercury-redstone-launch.jpg](spacecraft/capsules/mercury-redstone-launch.jpg) | Mercury-Redstone launch | NASA MSFC ([source](https://images.nasa.gov/details/6100319)) | Public domain (NASA) |
| [spacecraft/capsules/orion-pressure-vessel.jpg](spacecraft/capsules/orion-pressure-vessel.jpg) | Orion crew module structure | NASA LRC / Sean Smith ([source](https://images.nasa.gov/details/LRC-2013-00340)) | Public domain (NASA) |
| [spacecraft/capsules/orion-recovery-test.jpg](spacecraft/capsules/orion-recovery-test.jpg) | Orion test article with uprighting airbags | NASA LRC / David Bowman ([source](https://images.nasa.gov/details/LRC-2013-00363)) | Public domain (NASA) |
| [spacecraft/capsules/soyuz-docked-iss.jpg](spacecraft/capsules/soyuz-docked-iss.jpg) | Soyuz docked to the ISS | NASA JSC ([source](https://images.nasa.gov/details/iss034e042531)) | Public domain (NASA) |
| [spacecraft/capsules/soyuz.jpg](spacecraft/capsules/soyuz.jpg) | Soyuz spacecraft | NASA JSC ([source](https://images.nasa.gov/details/S73-27666)) | Public domain (NASA) |
| [spacecraft/cockpits/shuttle-flight-deck-window.jpg](spacecraft/cockpits/shuttle-flight-deck-window.jpg) | Shuttle flight deck aft windows | NASA JSC ([source](https://images.nasa.gov/details/41G-11-027)) | Public domain (NASA) |
| [spacecraft/cockpits/shuttle-flight-deck.jpg](spacecraft/cockpits/shuttle-flight-deck.jpg) | Space Shuttle flight deck | NASA JSC ([source](https://images.nasa.gov/details/61c-07-030)) | Public domain (NASA) |
| [spacecraft/engines/apollo-sps-engine.jpg](spacecraft/engines/apollo-sps-engine.jpg) | Apollo service module and SPS engine bell in space | NASA MSFC ([source](https://images.nasa.gov/details/7010516)) | Public domain (NASA) |
| [spacecraft/engines/f1-cluster-aft.jpg](spacecraft/engines/f1-cluster-aft.jpg) | Saturn V five-engine cluster, aft view | NASA KSC ([source](https://images.nasa.gov/details/KSC-2013-3239)) | Public domain (NASA) |
| [spacecraft/engines/f1-engine-detail.jpg](spacecraft/engines/f1-engine-detail.jpg) | F-1 engine plumbing and turbopump detail | NASA MSFC ([source](https://images.nasa.gov/details/6862832)) | Public domain (NASA) |
| [spacecraft/engines/f1-engine.jpg](spacecraft/engines/f1-engine.jpg) | F-1 engine (Saturn V first stage) | NASA MSFC ([source](https://images.nasa.gov/details/9903405)) | Public domain (NASA) |
| [spacecraft/engines/f1-engines-lineup.jpg](spacecraft/engines/f1-engines-lineup.jpg) | F-1 engines on the shop floor (scale) | NASA MSFC ([source](https://images.nasa.gov/details/6521185)) | Public domain (NASA) |
| [spacecraft/engines/ion-thruster-firing.jpg](spacecraft/engines/ion-thruster-firing.jpg) | Ion thruster firing in a vacuum chamber | NASA GRC ([source](https://images.nasa.gov/details/GRC-2006-C-01252)) | Public domain (NASA) |
| [spacecraft/engines/ion-thruster.jpg](spacecraft/engines/ion-thruster.jpg) | NEXT ion thrusters | NASA GRC ([source](https://images.nasa.gov/details/GRC-2005-C-00936)) | Public domain (NASA) |
| [spacecraft/engines/j2-engine.jpg](spacecraft/engines/j2-engine.jpg) | J-2 upper-stage engine | NASA MSFC ([source](https://images.nasa.gov/details/6520308)) | Public domain (NASA) |
| [spacecraft/engines/linear-aerospike-firing.jpg](spacecraft/engines/linear-aerospike-firing.jpg) | Linear aerospike engine test firing | NASA MSFC ([source](https://images.nasa.gov/details/0103149)) | Public domain (NASA) |
| [spacecraft/engines/nozzle-closeup.jpg](spacecraft/engines/nozzle-closeup.jpg) | Engine nozzle close-up | NASA KSC / NASA ([source](https://images.nasa.gov/details/KSC-20230116-PH-NAS01_0003)) | Public domain (NASA) |
| [spacecraft/engines/rl10-engine.jpg](spacecraft/engines/rl10-engine.jpg) | RL10 engine with extended nozzle | NASA KSC / NASA/Dimitri Gerondidakis ([source](https://images.nasa.gov/details/KSC-20160812-PH_DNG01_0258)) | Public domain (NASA) |
| [spacecraft/engines/rs25-test-firing.jpg](spacecraft/engines/rs25-test-firing.jpg) | RS-25 hot-fire test, Stennis | NASA SSC / Danny Nowlin ([source](https://images.nasa.gov/details/SSC20210116_GR8427)) | Public domain (NASA) |
| [spacecraft/engines/shuttle-oms-pod.jpg](spacecraft/engines/shuttle-oms-pod.jpg) | Space Shuttle OMS/RCS pod with engine | NASA KSC ([source](https://images.nasa.gov/details/KSC-03pd2474)) | Public domain (NASA) |
| [spacecraft/landers/apollo-csm-over-moon.jpg](spacecraft/landers/apollo-csm-over-moon.jpg) | Apollo CSM over the Moon | NASA JSC ([source](https://images.nasa.gov/details/as17-145-22254)) | Public domain (NASA) |
| [spacecraft/landers/apollo-lm-orbit.jpg](spacecraft/landers/apollo-lm-orbit.jpg) | Apollo Lunar Module in lunar orbit (legs, RCS quads) | NASA JSC ([source](https://images.nasa.gov/details/as17-149-22857)) | Public domain (NASA) |
| [spacecraft/landers/phoenix-lander.jpg](spacecraft/landers/phoenix-lander.jpg) | Phoenix lander on Mars (artist's concept): legs and solar arrays | NASA JPL / NASA/JPL-Caltech/University of Arizona/Max Planck Institute/SSV ([source](https://images.nasa.gov/details/PIA10760)) | Public domain (NASA) |
| [spacecraft/launch/night-launch-arc.jpg](spacecraft/launch/night-launch-arc.jpg) | Night launch trajectory arc | NASA KSC / SpaceX ([source](https://images.nasa.gov/details/KSC-20261013-PH-SPX01_0008)) | Public domain (NASA) |
| [spacecraft/launch/plume-high-altitude.jpg](spacecraft/launch/plume-high-altitude.jpg) | Plume expanding at high altitude (twilight 'jellyfish') | NASA KSC / NASA/Bill White ([source](https://images.nasa.gov/details/KSC-20261013-PH-BWW01_0002)) | Public domain (NASA) |
| [spacecraft/launch/plume-in-flight.jpg](spacecraft/launch/plume-in-flight.jpg) | Exhaust plume in flight | NASA JSC ([source](https://images.nasa.gov/details/S68-27365)) | Public domain (NASA) |
| [spacecraft/launch/saturn-v-liftoff.jpg](spacecraft/launch/saturn-v-liftoff.jpg) | Saturn V liftoff | NASA KSC ([source](https://images.nasa.gov/details/KSC-67PC-0435)) | Public domain (NASA) |
| [spacecraft/launch/shuttle-on-pad.jpg](spacecraft/launch/shuttle-on-pad.jpg) | Space Shuttle stack on the pad | NASA HQ / NASA/Bill Ingalls ([source](https://images.nasa.gov/details/201002060005HQ)) | Public domain (NASA) |
| [spacecraft/launch/shuttle-pad-39a.jpg](spacecraft/launch/shuttle-pad-39a.jpg) | Launch Complex 39A with fixed and rotating service structures | NASA KSC / NASA/KSC - DANIEL CASPER (IMCS) ([source](https://images.nasa.gov/details/KSC-2014-1721)) | Public domain (NASA) |
| [spacecraft/recovery/apollo-main-chutes.jpg](spacecraft/recovery/apollo-main-chutes.jpg) | Apollo main parachutes | NASA JSC / N/A ([source](https://images.nasa.gov/details/s71-41999)) | Public domain (NASA) |
| [spacecraft/recovery/apollo-splashdown-chutes.jpg](spacecraft/recovery/apollo-splashdown-chutes.jpg) | Apollo splashdown under three mains | NASA JSC / N/A ([source](https://images.nasa.gov/details/s71-43543)) | Public domain (NASA) |
| [spacecraft/recovery/ldsd-decelerator.jpg](spacecraft/recovery/ldsd-decelerator.jpg) | Low-density supersonic decelerator test vehicle | NASA JPL / NASA/JPL-Caltech ([source](https://images.nasa.gov/details/PIA18006)) | Public domain (NASA) |
| [spacecraft/recovery/supersonic-parachute.jpg](spacecraft/recovery/supersonic-parachute.jpg) | Supersonic ringsail parachute | NASA JPL / NASA/JPL-Caltech/Ames ([source](https://images.nasa.gov/details/PIA23916)) | Public domain (NASA) |
| [spacecraft/stages/apollo-saturn-v-cutaway.jpg](spacecraft/stages/apollo-saturn-v-cutaway.jpg) | Apollo spacecraft cutaway with launch escape tower | NASA MSFC ([source](https://images.nasa.gov/details/0100985)) | Public domain (NASA) |
| [spacecraft/stages/saturn-v-sic-assembly.jpg](spacecraft/stages/saturn-v-sic-assembly.jpg) | S-IC stage in assembly (thrust structure) | NASA MSFC ([source](https://images.nasa.gov/details/6416666)) | Public domain (NASA) |
| [spacecraft/stages/saturn-v-sic-engines.jpg](spacecraft/stages/saturn-v-sic-engines.jpg) | Saturn V S-IC first stage with F-1 engines | NASA KSC / NASA ([source](https://images.nasa.gov/details/KSC-68C-7912)) | Public domain (NASA) |
| [spacecraft/stages/saturn-v-sii-cutaway.jpg](spacecraft/stages/saturn-v-sii-cutaway.jpg) | S-II second stage cutaway diagram | NASA MSFC ([source](https://images.nasa.gov/details/9801810)) | Public domain (NASA) |
| [spacecraft/stages/saturn-v-sii-transport.jpg](spacecraft/stages/saturn-v-sii-transport.jpg) | S-II stage on transporter (scale, J-2 cluster) | NASA MSFC ([source](https://images.nasa.gov/details/9903176)) | Public domain (NASA) |
| [spacecraft/stages/saturn-v-sivb-cutaway.jpg](spacecraft/stages/saturn-v-sivb-cutaway.jpg) | S-IVB stage cutaway diagram | NASA MSFC ([source](https://images.nasa.gov/details/0100983)) | Public domain (NASA) |
| [spacecraft/stages/saturn-v-sivb.jpg](spacecraft/stages/saturn-v-sivb.jpg) | S-IVB third stage, aft end | NASA MSFC ([source](https://images.nasa.gov/details/6757813)) | Public domain (NASA) |
| [spacecraft/stages/shuttle-external-tank-cutaway.jpg](spacecraft/stages/shuttle-external-tank-cutaway.jpg) | Space Shuttle lightweight external tank cutaway | NASA MSFC ([source](https://images.nasa.gov/details/9801795)) | Public domain (NASA) |
| [spacecraft/stages/shuttle-external-tank.jpg](spacecraft/stages/shuttle-external-tank.jpg) | Space Shuttle external tank in the VAB | NASA MSFC ([source](https://images.nasa.gov/details/8219121)) | Public domain (NASA) |
| [spacecraft/stages/sls-core-stage-test-stand.jpg](spacecraft/stages/sls-core-stage-test-stand.jpg) | SLS core stage in the B-2 test stand | NASA SSC ([source](https://images.nasa.gov/details/DSC_7584)) | Public domain (NASA) |
| [spacecraft/stages/srb-aft-skirt.jpg](spacecraft/stages/srb-aft-skirt.jpg) | Solid rocket booster aft skirt and nozzle | NASA KSC ([source](https://images.nasa.gov/details/KSC-08pd3764)) | Public domain (NASA) |
| [spacecraft/stages/srb-segments.jpg](spacecraft/stages/srb-segments.jpg) | Solid rocket booster segments on rail cars | NASA KSC ([source](https://images.nasa.gov/details/KSC-08pd3763)) | Public domain (NASA) |
| [spacecraft/stages/srb-stacking-vab.jpg](spacecraft/stages/srb-stacking-vab.jpg) | Booster segment stacking in the VAB | NASA KSC / NASA/Kim Shiflett ([source](https://images.nasa.gov/details/KSC-20180130PH_KLS01_0008)) | Public domain (NASA) |
| [spacecraft/structures/grid-fin.jpg](spacecraft/structures/grid-fin.jpg) | Grid fin close-up | NASA JSC ([source](https://images.nasa.gov/details/jsc2024e050142)) | Public domain (NASA) |
| [spacecraft/structures/iss-radiator.jpg](spacecraft/structures/iss-radiator.jpg) | ISS radiator panel | NASA MSFC ([source](https://images.nasa.gov/details/0203030)) | Public domain (NASA) |
| [spacecraft/structures/iss-solar-arrays.jpg](spacecraft/structures/iss-solar-arrays.jpg) | ISS with full solar arrays | NASA MSFC ([source](https://images.nasa.gov/details/0100333)) | Public domain (NASA) |
| [spacecraft/structures/payload-fairing-closed.jpg](spacecraft/structures/payload-fairing-closed.jpg) | Encapsulated payload fairing | NASA KSC / Sydney Rohde (Rocz) ([source](https://images.nasa.gov/details/KSC-20260824-PH-SER01_0005)) | Public domain (NASA) |
| [spacecraft/structures/payload-fairing-halves.jpg](spacecraft/structures/payload-fairing-halves.jpg) | Payload fairing halves | NASA JPL / NASA ([source](https://images.nasa.gov/details/PIA15029)) | Public domain (NASA) |
| [spacecraft/structures/solar-array-closeup.jpg](spacecraft/structures/solar-array-closeup.jpg) | Solar array blanket close-up | NASA JSC / Chris Hadfield ([source](https://images.nasa.gov/details/iss035e013902)) | Public domain (NASA) |
| [spacecraft/thermal/heat-shield-underside.jpg](spacecraft/thermal/heat-shield-underside.jpg) | Heat shield inspection | NASA MSFC / CHARLES BEASON ([source](https://images.nasa.gov/details/MSFC-1500551)) | Public domain (NASA) |
| [spacecraft/thermal/mercury-heatshield-arcjet.jpg](spacecraft/thermal/mercury-heatshield-arcjet.jpg) | Capsule heat-shield model in a high-temperature test (reentry heating) | NASA ARC / Joe March ([source](https://images.nasa.gov/details/ARC-1962-A-28917-3)) | Public domain (NASA) |
| [spacecraft/thermal/orbiter-tile-closeup.jpg](spacecraft/thermal/orbiter-tile-closeup.jpg) | Single thermal protection tile | NASA KSC ([source](https://images.nasa.gov/details/KSC-2011-1476)) | Public domain (NASA) |
| [spacecraft/thermal/orbiter-tiles-belly.jpg](spacecraft/thermal/orbiter-tiles-belly.jpg) | Orbiter belly thermal protection tiles | NASA KSC ([source](https://images.nasa.gov/details/KSC-2011-1402)) | Public domain (NASA) |
| [spacecraft/thermal/orion-heat-shield.jpg](spacecraft/thermal/orion-heat-shield.jpg) | Orion ablative heat shield | NASA JSC / EMMETT GIVEN ([source](https://images.nasa.gov/details/jsc2022e044405)) | Public domain (NASA) |

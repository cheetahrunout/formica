#!/usr/bin/env python3
"""Check 3.2: can it happen? Sums that show whether a rule can ever fire.

    python3 spec/checks/reach.py [-v]

Each rule below was found by hand once, too late. A gap that a later step repairs is
listed in reach.toml; it fails here as soon as it is repaired and still listed, or its
step is done and it still fails.
"""
import math, sys
from common import *

R, CFG = registry(), data("reach.toml")
STEPS = ["0", "1", "2", "3a", "3b", "3c", "3d", "3e", "3f", "3g", "3h", "3i"]
FACT = {k: v["value"] for k, v in CFG["facts"].items()}

def v(name, end=None):
    """The v2 value, or one end of the sweep (0 low, 1 high)."""
    rec = R[name]
    if end is not None and "v2_sweep" in rec: return rec["v2_sweep"][end]
    if "v2_value" not in rec: raise KeyError(name + " has no value")
    return rec["v2_value"]

def checks():
    """(id, passes, what the numbers are)"""
    cold, tick, step = v("THERM_LO"), v("MOTION_DT"), v("FIELD_STEP")
    walk = v("SPEED") * tick
    # -- marks against the numbers they are stored in, and the thresholds that read them
    for dep in ("HOME_DEP", "TRAIL_BASE"):
        one = v(dep) * walk * cold / (v("MARK_STRIP_W") * v("FIELD_RES"))
        yield "%s_is_stored" % dep.lower(), one >= 100 * step, "one cold tick lays %.2g per mm2, a step is %.0e" % (one, step)
    low = min(v(n) for n in ("TRAIL_LOST", "JUNCTION_MARK_MIN", "NEST_MARK_THRESHOLD") if "v2_value" in R[n])
    yield "small_marks_fade_below_every_threshold", 100 * step <= v("FIELD_EPS") <= low / 10, "zero below %.2g; the smallest threshold is %.2g" % (v("FIELD_EPS"), low)
    top = v("SPEED") * v("HOME_DEP") * v("HOME_EVAP", 1) / FACT["wall_per_worker"]
    yield "home_mark_stays_below_its_cap", top < v("HOME_MAX") < 2 ** 32 * step, "all walking: %.0f per mm2; cap %.0f; largest number stored %.0f" % (top, v("HOME_MAX"), 2 ** 32 * step)
    # -- one source of sugar, one trail: how many workers must fetch to keep it alive
    rho = min(v("TRAIL_MAX"), v("TRAIL_BASE") / v("MARK_STRIP_W"))
    lasts = v("TRAIL_EVAP") * math.log(rho / v("TRAIL_LOST"))
    workers = v("DAY_SECONDS") / lasts * 0.8 / v("METAB")
    yield "a_colony_can_keep_one_trail", workers <= FACT["peak_workers"] / 4, "one pass lasts %.0f motion-s; %.0f workers' sugar keeps it alive" % (lasts, workers)
    # -- thresholds in pairs
    pairs = [("TROPH_MIN_CROP", "EXIT_CROP"), ("EXIT_CROP", "FAT_FROM"), ("FAT_FROM", "HUNGRY"), ("HUNGRY", "CROP_MAX"), ("LARVA_BEG", "LARVA_STALL"),
             ("SENS_MIN", "SENS_MAX"), ("FILL_USE", "DIG_USE"), ("CHILL_OPT_LO", "CHILL_OPT_HI"), ("FOOD_R_MIN", "FOOD_R_MAX"), ("DIG_SEEK_MIN", "DIG_PATIENCE")]
    for a, b in pairs:
        yield "%s_below_%s" % (a.lower(), b.lower()), v(a) < v(b), "%s and %s" % (v(a), v(b))
    yield "dig_seek_sweep_stays_reachable", v("DIG_SEEK_MIN", 1) < v("DIG_PATIENCE"), "swept to %s mm of %s" % (v("DIG_SEEK_MIN", 1), v("DIG_PATIENCE"))
    most = v("LARVA_STALL") if FACT["fed_larva_hunger_stops"] else math.inf
    yield "unfed_larva_can_starve", most >= v("LARVA_STARVE"), "hunger stops at %s; she dies above %s" % (most, v("LARVA_STARVE"))
    yield "queen_can_always_feed_or_recycle", v("Q_CANNIB_AT") >= v("Q_MEAL_CROP"), "a meal costs %s; she recycles below %s" % (v("Q_MEAL_CROP"), v("Q_CANNIB_AT"))
    # -- lengths
    turn = v("SPEED") / v("TURN")
    yield "waypoint_can_be_reached", turn <= v("MEM_ARRIVE_R"), "turning circle %.1f mm, counts as reached within %.1f" % (turn, v("MEM_ARRIVE_R"))
    yield "a_tick_cannot_cross_a_wall", walk * v("THERM_HI") < v("BODY_R"), "%.2f mm per warm tick, bead radius %.2f" % (walk * v("THERM_HI"), v("BODY_R"))
    yield "queen_fits_the_shaft", v("QUEEN_BODY_R") + v("QUEEN_GASTER_ALLOW") + v("CLEAR_TOL") < v("FOUND_SHAFT_D") / 2, "needs %.2f of %.2f mm" % (v("QUEEN_BODY_R") + v("QUEEN_GASTER_ALLOW") + v("CLEAR_TOL"), v("FOUND_SHAFT_D") / 2)
    yield "two_ends_of_a_trip_fit", 2 * v("FOOD_R_MAX") < v("TRIP_MAX"), "food at most %s mm out, %s mm of path" % (v("FOOD_R_MAX"), v("TRIP_MAX"))
    out = v("SCOUT_STRAIGHT_FRAC") * v("TRIP_MAX")
    yield "scouts_search_where_the_food_is", v("FOOD_R_MIN") <= out <= v("FOOD_R_MAX"), "straight out for %.0f mm; food lies at %s to %s" % (out, v("FOOD_R_MIN"), v("FOOD_R_MAX"))
    yield "a_carry_fits_its_budget", max(v("BROOD_SIGMA")) * max(v("LITERAL_carry_distance_spread")) <= v("BROOD_CARRY_MAX"), "longest draw %.1f mm of %s" % (max(v("BROOD_SIGMA")) * max(v("LITERAL_carry_distance_spread")), v("BROOD_CARRY_MAX"))
    yield "settling_finds_a_lower_place", v("SETTLE_REACH") >= 4 * v("GEOM_RES"), "%s mm, at least four voxels" % v("SETTLE_REACH")
    # -- rates and times against what they are measured by
    delay = 1 / v("LEAVE_RATE_S") / v("DAY_SECONDS")
    yield "leaving_is_graded_not_a_switch", delay * 10 * v("METAB") >= 0.01, "an empty ant waits %.4f sim-days (ten times that at high hp); her crop falls %.5f meanwhile" % (delay, delay * 10 * v("METAB"))
    gain = R["PDRIVE_GAIN"].get("v2_value")
    yield "one_larva_does_not_trigger_at_once", gain is not None, "PDRIVE_GAIN is %s" % gain
    starts = -v("USE_TAU") * math.log(1 - v("DIG_USE") / FACT["densest"]) * 24
    yield "digging_can_start_in_time", FACT["dig_drive"] != "use mark" or starts < FACT["dig_half_hours"], "the mark reaches DIG_USE after %.0f h at the densest packing; half the nest is wanted in %s h" % (starts, FACT["dig_half_hours"])
    yield "a_fill_can_happen_before_it_is_measured", v("CELL_COMMIT") < FACT["refill_day"], "surfaces can be filled after %s days; measured on day %s" % (v("CELL_COMMIT"), FACT["refill_day"])
    burn = FACT["hunger_days"] * v("METAB")
    yield "the_hunger_fixture_makes_ants_hungry", burn >= v("CROP_MAX") - v("EXIT_CROP"), "%s days burn %.2f crop; from full to hungry is %.2f" % (FACT["hunger_days"], burn, v("CROP_MAX") - v("EXIT_CROP"))
    yield "the_hunger_fixture_empties_every_store", FACT["starve_days"] * v("METAB") >= v("CROP_MAX") + v("FAT_MAX"), "%s days burn %.2f; crop and fat hold %.2f" % (FACT["starve_days"], FACT["starve_days"] * v("METAB"), v("CROP_MAX") + v("FAT_MAX"))
    carry = max(v("BROOD_SIGMA")) * max(v("LITERAL_carry_distance_spread"))
    reach = v("SOIL_TAU") * math.log(v("SURF_WARM") * (1 - math.exp(-carry / v("SOIL_TAU"))) / v("BROOD_T_MARGIN"))
    yield "brood_warmth_rule_reaches_the_nest", reach > v("SOIL_DEPTH") / 4, "the longest carry, %.0f mm straight down, crosses %s C only above %.0f mm depth" % (carry, v("BROOD_T_MARGIN"), reach)
    # -- winter
    warmest_need = v("SEASON.TMEAN") - v("SEASON.TAMP")
    yield "winter_is_cold_enough_to_count", warmest_need < v("WAKE_T") < v("SEASON.TMEAN") + v("SEASON.TAMP"), "the year runs from %s to %s C; she wakes at %s" % (warmest_need, v("SEASON.TMEAN") + v("SEASON.TAMP"), v("WAKE_T"))
    yield "the_clock_leaves_room_for_winter", v("GLASS_LEN") + v("CHILL_NEED") < v("SEASON.YEAR"), "%s + %s of %s days" % (v("GLASS_LEN"), v("CHILL_NEED"), v("SEASON.YEAR"))

def main():
    r, verbose, seen = Report("every rule can fire, or is listed with the step that repairs it"), "-v" in sys.argv, set()
    for k, f in CFG["facts"].items():
        r.ok(f["text"] in " ".join(read(f["file"]).split()), "fact '%s': %s no longer says \"%s\"; read it again and correct reach.toml" % (k, f["file"], f["text"]))
    done = STEPS.index(CFG["now"]["step"])
    for name, passes, why in checks():
        seen.add(name)
        gap = CFG["known_gaps"].get(name)
        if verbose: print("   %-5s %-42s %s" % ("yes" if passes else "gap " + gap[0] if gap else "NO", name, why))
        r.ok(passes or gap, "%s: %s" % (name, why))
        r.ok(not (passes and gap), "%s now passes; take it out of reach.toml" % name)
        if gap: r.ok(STEPS.index(gap[0]) > done, "%s was to be repaired at step %s: %s" % (name, gap[0], why))
    r.ok(set(CFG["known_gaps"]) <= seen, "reach.toml lists unknown checks: %s" % sorted(set(CFG["known_gaps"]) - seen))
    print("     %d gaps wait for a later step" % len(CFG["known_gaps"]))
    return r.done()

if __name__ == "__main__":
    sys.exit(0 if main() else 1)

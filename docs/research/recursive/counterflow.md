# When a team should grow as the pool shrinks

With no new hires, changing `(0,0 | 3,1)` to `(1,1 | 1,0)` takes one departure and at least two transfers from the right team to the left. Charging only for the net loss of one worker misses both moves.

## When does a smaller system need an extra slot?

Two clients use dedicated providers A and B. Each live provider occupies one slot. Deploy one provider, reroute one client or retire one unused provider per action, without interrupting service.

* If only a new provider S can serve both clients, **two slots leave no legal first move**. Neither client can switch, neither provider can retire, and S cannot start. Three slots suffice: deploy S, switch the first client, retire A, switch the second, retire B. All five actions are necessary: one deployment, two switches and two retirements.
* If A can serve both, **two slots suffice**. Switch the second client to A and retire B.

Keeping an idle fallback for a known interval $d$ costs $d$ times its rent per tick. Compare that with the cost to rebuild on return. An unknown return time makes this a comparison after the fact, not a forecast.

## A transfer price cannot buy a license or a ready worker

Two workers start on A. Each can serve two jobs per shift there. Only one may transfer to B, where that worker can serve one job in the first shift after moving and two thereafter. Returning to A restores full capacity immediately. For this example charge 3 per transfer, 6 per idle worker-shift on B and 9 per unserved job. Jobs expire at the end of each shift.

The first shift has two jobs on A and none on B. Moving the eligible worker to B costs $3+6=9$ without missing a job. Whether that pays depends on the second shift:

* **Two jobs on each queue:** preparation costs 9 in total. Waiting to transfer costs $3+9=12$ because B misses one job. Never transferring costs 18.
* **Four jobs on A:** sending the worker back costs another 3, for 12 in total. Staying on A throughout costs zero.

Both futures have the same total demand. Even an exact forecast of that total cannot tell the planner whether to move early.

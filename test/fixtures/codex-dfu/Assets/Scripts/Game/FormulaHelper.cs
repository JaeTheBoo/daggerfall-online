// Stand-in for the Daggerfall Unity file of this name, for test/tooling/codex.test.js on a checkout with no
// Daggerfall Unity copy. Only its names and line count matter to the tests.
using UnityEngine;

namespace DaggerfallWorkshop.Game
{
    public class FormulaHelper : MonoBehaviour
    {
        public static int CalculateAttackDamage(int minDamage, int maxDamage)
        {
            return Random.Range(minDamage, maxDamage + 1);
        }


































    }
}
